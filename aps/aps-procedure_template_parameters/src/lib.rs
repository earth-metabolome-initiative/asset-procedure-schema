#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_template_parameters;
pub mod asset_outcome_kinds_model {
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
    /// What happens to an asset flowing through a step once a run of it ended.
    /// `again` runs a repeated step's next iteration, `done` closes the step
    /// for the asset, and `failed` takes the asset out of the parent's flow.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = asset_outcome_kinds)]
    pub struct AssetOutcomeKind {
        /// Outcome name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<asset_outcome_kinds::id>
        for <asset_outcome_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::asset_outcome_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_outcome_kinds::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::asset_outcome_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_outcome_kinds::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use asset_outcome_kinds_model::*;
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
pub mod procedure_asset_choice_inputs_model {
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
    /// A value the evaluation of a choice read for one of its step's decision
    /// variables, as the device uploaded it with the run.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        run_namespace_id,
        run_id,
        flowing_binding_namespace_id,
        flowing_binding_id,
        variable_namespace_id,
        variable_id,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(
        foreign_key(
            (
                run_namespace_id,
                run_id,
                flowing_binding_namespace_id,
                flowing_binding_id,
                step_namespace_id,
                step_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_parameters::procedure_asset_choices::run_namespace_id,
                ::aps_procedure_template_parameters::procedure_asset_choices::run_id,
                ::aps_procedure_template_parameters::procedure_asset_choices::flowing_binding_namespace_id,
                ::aps_procedure_template_parameters::procedure_asset_choices::flowing_binding_id,
                ::aps_procedure_template_parameters::procedure_asset_choices::step_namespace_id,
                ::aps_procedure_template_parameters::procedure_asset_choices::step_id,
                ::aps_procedure_template_parameters::procedure_asset_choices::organization_namespace_id,
                ::aps_procedure_template_parameters::procedure_asset_choices::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                variable_namespace_id,
                variable_id,
                step_namespace_id,
                step_id,
                value_kind_id
            ),
            (
                ::aps_procedure_template_parameters::procedure_template_decision_variables::namespace_id,
                ::aps_procedure_template_parameters::procedure_template_decision_variables::id,
                ::aps_procedure_template_parameters::procedure_template_decision_variables::step_namespace_id,
                ::aps_procedure_template_parameters::procedure_template_decision_variables::step_id,
                ::aps_procedure_template_parameters::procedure_template_decision_variables::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                run_namespace_id,
                run_id,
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
    #[diesel(table_name = procedure_asset_choice_inputs)]
    pub struct ProcedureAssetChoiceInput {
        /// Namespace of `run_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_namespace_id: ::rosetta_uuid::Uuid,
        /// Run of the choice.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_id: ::rosetta_uuid::Uuid,
        /// Namespace of `flowing_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run's binding the choice was made for.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step of the choice.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Decision variable of the step the value was read for.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Kind of the variable's value.
        #[infallible]
        value_kind_id: String,
        /// Value of a number variable.
        number_value: Option<f64>,
        /// Value of a text variable.
        text_value: Option<String>,
        /// Value of a boolean variable.
        #[infallible]
        boolean_value: Option<bool>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_asset_choice_inputs::number_value>
        for <procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if number_value.partial_cmp(&f64::NEG_INFINITY).is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_asset_choice_inputs::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if number_value.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_asset_choice_inputs::number_value::NAME],
                        "number_value < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_asset_choice_inputs::text_value>
        for <procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(text_value: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if text_value.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_asset_choice_inputs::text_value::NAME,
                    ),
                );
            }
            if text_value.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_asset_choice_inputs::text_value::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_asset_choice_inputs::table>
        for <procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(number_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_choice_inputs::number_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_choice_inputs::value_kind_id,
                >>::may_get_column_ref(self),
            ) && (*number_value).is_some() != (value_kind_id.as_str() == "number")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_choice_inputs::number_value::NAME,
                            crate::procedure_asset_choice_inputs::value_kind_id::NAME,
                        ],
                        "(number_value IS NOT NULL) = (value_kind_id = 'number')",
                    ),
                );
            }
            if let (Some(text_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_choice_inputs::text_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_choice_inputs::value_kind_id,
                >>::may_get_column_ref(self),
            ) && text_value.as_deref().is_some() != (value_kind_id.as_str() == "text")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_choice_inputs::text_value::NAME,
                            crate::procedure_asset_choice_inputs::value_kind_id::NAME,
                        ],
                        "(text_value IS NOT NULL) = (value_kind_id = 'text')",
                    ),
                );
            }
            if let (Some(boolean_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_choice_inputs::boolean_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_choice_inputs::value_kind_id,
                >>::may_get_column_ref(self),
            ) && (*boolean_value).is_some() != (value_kind_id.as_str() == "boolean")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_choice_inputs::boolean_value::NAME,
                            crate::procedure_asset_choice_inputs::value_kind_id::NAME,
                        ],
                        "(boolean_value IS NOT NULL) = (value_kind_id = 'boolean')",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureAssetChoiceInput {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureAssetChoiceInputKey {
            ProcedureAssetChoiceInputKey {
                run_namespace_id: self.run_namespace_id,
                run_id: self.run_id,
                flowing_binding_namespace_id: self.flowing_binding_namespace_id,
                flowing_binding_id: self.flowing_binding_id,
                variable_namespace_id: self.variable_namespace_id,
                variable_id: self.variable_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `procedure_asset_choice_inputs`.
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
    pub struct ProcedureAssetChoiceInputKey {
        /// The `run_namespace_id` column of the key.
        pub run_namespace_id: ::rosetta_uuid::Uuid,
        /// The `run_id` column of the key.
        pub run_id: ::rosetta_uuid::Uuid,
        /// The `flowing_binding_namespace_id` column of the key.
        pub flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `flowing_binding_id` column of the key.
        pub flowing_binding_id: ::rosetta_uuid::Uuid,
        /// The `variable_namespace_id` column of the key.
        pub variable_namespace_id: ::rosetta_uuid::Uuid,
        /// The `variable_id` column of the key.
        pub variable_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_asset_choice_inputs` row from one
    /// key on its builder.
    pub trait SetProcedureAssetChoiceInputKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureAssetChoiceInputKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureAssetChoiceInputKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureAssetChoiceInputKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_asset_choice_inputs::table>
            + ::diesel_builders::SetColumn<procedure_asset_choice_inputs::run_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_choice_inputs::run_id>
            + ::diesel_builders::SetColumn<
                procedure_asset_choice_inputs::flowing_binding_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_asset_choice_inputs::flowing_binding_id>
            + ::diesel_builders::SetColumn<procedure_asset_choice_inputs::variable_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_choice_inputs::variable_id>
            + ::diesel_builders::SetColumn<procedure_asset_choice_inputs::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_choice_inputs::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureAssetChoiceInputKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::run_namespace_id,
            >::set_column(self, key.run_namespace_id);
            ::diesel_builders::SetColumn::<procedure_asset_choice_inputs::run_id>::set_column(
                self, key.run_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::flowing_binding_namespace_id,
            >::set_column(self, key.flowing_binding_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::flowing_binding_id,
            >::set_column(self, key.flowing_binding_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::variable_namespace_id,
            >::set_column(self, key.variable_namespace_id);
            ::diesel_builders::SetColumn::<procedure_asset_choice_inputs::variable_id>::set_column(
                self,
                key.variable_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_asset_choice_inputs` row
    /// from one key on its builder.
    pub trait TrySetProcedureAssetChoiceInputKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetChoiceInputKey,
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
            key: ProcedureAssetChoiceInputKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureAssetChoiceInputKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_asset_choice_inputs::table>
            + ::diesel_builders::TrySetColumn<procedure_asset_choice_inputs::run_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_choice_inputs::run_id>
            + ::diesel_builders::TrySetColumn<
                procedure_asset_choice_inputs::flowing_binding_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_asset_choice_inputs::flowing_binding_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_choice_inputs::variable_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_choice_inputs::variable_id>
            + ::diesel_builders::TrySetColumn<
                procedure_asset_choice_inputs::organization_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_asset_choice_inputs::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choice_inputs::run_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_asset_choice_inputs::run_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choice_inputs::flowing_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choice_inputs::flowing_binding_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choice_inputs::variable_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_asset_choice_inputs::variable_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choice_inputs::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choice_inputs::organization_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetChoiceInputKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choice_inputs::run_namespace_id,
            >::try_set_column(self, key.run_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choice_inputs::run_id,
            >::try_set_column(self, key.run_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choice_inputs::flowing_binding_namespace_id,
            >::try_set_column(self, key.flowing_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choice_inputs::flowing_binding_id,
            >::try_set_column(self, key.flowing_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choice_inputs::variable_namespace_id,
            >::try_set_column(self, key.variable_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choice_inputs::variable_id,
            >::try_set_column(self, key.variable_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choice_inputs::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choice_inputs::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureAssetChoiceInputKey>
        for (
            procedure_asset_choice_inputs::run_namespace_id,
            procedure_asset_choice_inputs::run_id,
            procedure_asset_choice_inputs::flowing_binding_namespace_id,
            procedure_asset_choice_inputs::flowing_binding_id,
            procedure_asset_choice_inputs::variable_namespace_id,
            procedure_asset_choice_inputs::variable_id,
            procedure_asset_choice_inputs::organization_namespace_id,
            procedure_asset_choice_inputs::organization_id,
        )
    {
        type Output = <(
            procedure_asset_choice_inputs::run_namespace_id,
            procedure_asset_choice_inputs::run_id,
            procedure_asset_choice_inputs::flowing_binding_namespace_id,
            procedure_asset_choice_inputs::flowing_binding_id,
            procedure_asset_choice_inputs::variable_namespace_id,
            procedure_asset_choice_inputs::variable_id,
            procedure_asset_choice_inputs::organization_namespace_id,
            procedure_asset_choice_inputs::organization_id,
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
        fn eq_all(self, key: ProcedureAssetChoiceInputKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.run_namespace_id,
                    key.run_id,
                    key.flowing_binding_namespace_id,
                    key.flowing_binding_id,
                    key.variable_namespace_id,
                    key.variable_id,
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choice_inputs,
        ::aps_procedure_template_parameters::procedure_asset_choices
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choice_inputs,
        ::aps_procedure_template_parameters::procedure_template_decision_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choice_inputs,
        ::aps_procedure_templates::procedures
    );
}
pub use procedure_asset_choice_inputs_model::*;
pub mod procedure_asset_choices_model {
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
    /// The alternative a run of an alternative step took for an asset flowing
    /// through it, with the alternative the step's expressions proposed on the
    /// device and why the performer took another. No proposal means the
    /// expressions did not reduce to one alternative.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        run_namespace_id,
        run_id,
        flowing_binding_namespace_id,
        flowing_binding_id,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(
        foreign_key(
            (
                run_namespace_id,
                run_id,
                chosen_template_namespace_id,
                chosen_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id,
                ::aps_procedure_templates::procedures::procedure_template_namespace_id,
                ::aps_procedure_templates::procedures::procedure_template_id,
                ::aps_procedure_templates::procedures::organization_namespace_id,
                ::aps_procedure_templates::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                run_namespace_id,
                run_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id,
                ::aps_procedure_templates::procedures::parent_procedure_namespace_id,
                ::aps_procedure_templates::procedures::parent_procedure_id,
                ::aps_procedure_templates::procedures::organization_namespace_id,
                ::aps_procedure_templates::procedures::organization_id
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
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id,
                ::aps_procedure_templates::procedures::procedure_template_namespace_id,
                ::aps_procedure_templates::procedures::procedure_template_id,
                ::aps_procedure_templates::procedures::organization_namespace_id,
                ::aps_procedure_templates::procedures::organization_id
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
                chosen_template_namespace_id,
                chosen_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::step_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_id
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
                proposed_template_namespace_id,
                proposed_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::step_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                flowing_binding_namespace_id,
                flowing_binding_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_assets::procedure_assets::namespace_id,
                ::aps_assets::procedure_assets::id,
                ::aps_assets::procedure_assets::procedure_namespace_id,
                ::aps_assets::procedure_assets::procedure_id,
                ::aps_assets::procedure_assets::organization_namespace_id,
                ::aps_assets::procedure_assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                run_namespace_id,
                run_id,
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
    #[diesel(table_name = procedure_asset_choices)]
    pub struct ProcedureAssetChoice {
        /// Namespace of `run_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_namespace_id: ::rosetta_uuid::Uuid,
        /// Run of the step that took the asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run the asset flows through.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step of the parent's template the run performs.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `chosen_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative the run took, its template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `flowing_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run's binding of the asset in the step's flow slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the runs.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `proposed_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        proposed_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Alternative the step's expressions proposed for the asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        proposed_template_id: Option<::rosetta_uuid::Uuid>,
        /// Why the performer took another alternative than the proposed one.
        override_reason: Option<String>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_asset_choices::run_namespace_id,
        procedure_asset_choices::run_id,
        procedure_asset_choices::flowing_binding_namespace_id,
        procedure_asset_choices::flowing_binding_id,
        procedure_asset_choices::step_namespace_id,
        procedure_asset_choices::step_id,
        procedure_asset_choices::organization_namespace_id,
        procedure_asset_choices::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_asset_choices::override_reason>
        for <procedure_asset_choices::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(override_reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if override_reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_asset_choices::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_asset_choices::override_reason::NAME,
                    ),
                );
            }
            if override_reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_asset_choices::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_asset_choices::override_reason::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_asset_choices::table>
        for <procedure_asset_choices::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(proposed_template_namespace_id), Some(proposed_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_choices::proposed_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_choices::proposed_template_id,
                >>::may_get_column_ref(self),
            ) && (*proposed_template_namespace_id).is_none() != (*proposed_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_choices::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_choices::proposed_template_namespace_id::NAME,
                            crate::procedure_asset_choices::proposed_template_id::NAME,
                        ],
                        "(proposed_template_namespace_id IS NULL) = (proposed_template_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(proposed_template_namespace_id),
                Some(proposed_template_id),
                Some(chosen_template_namespace_id),
                Some(chosen_template_id),
                Some(override_reason),
            ) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_asset_choices::proposed_template_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_asset_choices::proposed_template_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_asset_choices::chosen_template_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_asset_choices::chosen_template_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_asset_choices::override_reason,
                    >>::may_get_column_ref(self),
                )
                && (match (
                    match (
                        (*proposed_template_namespace_id)
                            .zip(Some(*chosen_template_namespace_id))
                            .map(|(left, right)| left == right),
                        (*proposed_template_id)
                            .zip(Some(*chosen_template_id))
                            .map(|(left, right)| left == right),
                    ) {
                        (Some(false), _) | (_, Some(false)) => Some(false),
                        (Some(_), Some(_)) => Some(!false),
                        _ => None,
                    },
                    match (Some(override_reason.as_deref().is_some()), {
                        static PATTERN: ::std::sync::LazyLock<::regex::Regex> =
                            ::std::sync::LazyLock::new(|| {
                                ::regex::Regex::new(
                                        "[\0-\u{8}\u{e}-\u{1f}!-\u{84}\u{86}-\u{9f}¡-ᙿᚁ-\u{1fff}\u{200b}-‧\u{202a}-\u{202e}‰-⁞\u{2060}-⿿、-\u{10ffff}]",
                                    )
                                    .expect(
                                        "synql compiled the pattern when generating this crate",
                                    )
                            });
                        override_reason.as_deref().map(|text| PATTERN.is_match(text))
                    }) {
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
                        <crate::procedure_asset_choices::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_choices::proposed_template_namespace_id::NAME,
                            crate::procedure_asset_choices::chosen_template_namespace_id::NAME,
                            crate::procedure_asset_choices::proposed_template_id::NAME,
                            crate::procedure_asset_choices::chosen_template_id::NAME,
                            crate::procedure_asset_choices::override_reason::NAME,
                        ],
                        "(proposed_template_namespace_id, proposed_template_id) = (chosen_template_namespace_id, chosen_template_id) OR (override_reason IS NOT NULL AND (override_reason ~ '[^[:space:]]'))",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureAssetChoice {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureAssetChoiceKey {
            ProcedureAssetChoiceKey {
                run_namespace_id: self.run_namespace_id,
                run_id: self.run_id,
                flowing_binding_namespace_id: self.flowing_binding_namespace_id,
                flowing_binding_id: self.flowing_binding_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `procedure_asset_choices`.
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
    pub struct ProcedureAssetChoiceKey {
        /// The `run_namespace_id` column of the key.
        pub run_namespace_id: ::rosetta_uuid::Uuid,
        /// The `run_id` column of the key.
        pub run_id: ::rosetta_uuid::Uuid,
        /// The `flowing_binding_namespace_id` column of the key.
        pub flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `flowing_binding_id` column of the key.
        pub flowing_binding_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_asset_choices` row from one key on
    /// its builder.
    pub trait SetProcedureAssetChoiceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureAssetChoiceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureAssetChoiceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureAssetChoiceKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_asset_choices::table>
            + ::diesel_builders::SetColumn<procedure_asset_choices::run_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_choices::run_id>
            + ::diesel_builders::SetColumn<procedure_asset_choices::flowing_binding_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_choices::flowing_binding_id>
            + ::diesel_builders::SetColumn<procedure_asset_choices::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_choices::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureAssetChoiceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_asset_choices::run_namespace_id>::set_column(
                self,
                key.run_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_asset_choices::run_id>::set_column(
                self, key.run_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_choices::flowing_binding_namespace_id,
            >::set_column(self, key.flowing_binding_namespace_id);
            ::diesel_builders::SetColumn::<procedure_asset_choices::flowing_binding_id>::set_column(
                self,
                key.flowing_binding_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_choices::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<procedure_asset_choices::organization_id>::set_column(
                self,
                key.organization_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_asset_choices` row from
    /// one key on its builder.
    pub trait TrySetProcedureAssetChoiceKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetChoiceKey,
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
            key: ProcedureAssetChoiceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureAssetChoiceKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_asset_choices::table>
            + ::diesel_builders::TrySetColumn<procedure_asset_choices::run_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_choices::run_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_choices::flowing_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_choices::flowing_binding_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_choices::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_choices::organization_id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_asset_choices::run_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_asset_choices::run_id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choices::flowing_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_asset_choices::flowing_binding_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choices::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_asset_choices::organization_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetChoiceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choices::run_namespace_id,
            >::try_set_column(self, key.run_namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_asset_choices::run_id>::try_set_column(
                self, key.run_id,
            )?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choices::flowing_binding_namespace_id,
            >::try_set_column(self, key.flowing_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choices::flowing_binding_id,
            >::try_set_column(self, key.flowing_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choices::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choices::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureAssetChoiceKey>
        for (
            procedure_asset_choices::run_namespace_id,
            procedure_asset_choices::run_id,
            procedure_asset_choices::flowing_binding_namespace_id,
            procedure_asset_choices::flowing_binding_id,
            procedure_asset_choices::organization_namespace_id,
            procedure_asset_choices::organization_id,
        )
    {
        type Output = <(
            procedure_asset_choices::run_namespace_id,
            procedure_asset_choices::run_id,
            procedure_asset_choices::flowing_binding_namespace_id,
            procedure_asset_choices::flowing_binding_id,
            procedure_asset_choices::organization_namespace_id,
            procedure_asset_choices::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureAssetChoiceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.run_namespace_id,
                    key.run_id,
                    key.flowing_binding_namespace_id,
                    key.flowing_binding_id,
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choices,
        ::aps_assets::procedure_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choices,
        ::aps_procedure_templates::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choices,
        ::aps_procedure_templates::procedures
    );
}
pub use procedure_asset_choices_model::*;
pub mod procedure_asset_outcome_inputs_model {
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
    /// A value a decision read for one of its step's decision variables, as the
    /// device uploaded it with the outcome.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        parent_procedure_namespace_id,
        parent_procedure_id,
        step_namespace_id,
        step_id,
        flowing_binding_namespace_id,
        flowing_binding_id,
        iteration,
        organization_namespace_id,
        organization_id,
        variable_namespace_id,
        variable_id
    ))]
    #[table_model(
        foreign_key(
            (
                parent_procedure_namespace_id,
                parent_procedure_id,
                step_namespace_id,
                step_id,
                flowing_binding_namespace_id,
                flowing_binding_id,
                iteration,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_parameters::procedure_asset_outcomes::parent_procedure_namespace_id,
                ::aps_procedure_template_parameters::procedure_asset_outcomes::parent_procedure_id,
                ::aps_procedure_template_parameters::procedure_asset_outcomes::step_namespace_id,
                ::aps_procedure_template_parameters::procedure_asset_outcomes::step_id,
                ::aps_procedure_template_parameters::procedure_asset_outcomes::flowing_binding_namespace_id,
                ::aps_procedure_template_parameters::procedure_asset_outcomes::flowing_binding_id,
                ::aps_procedure_template_parameters::procedure_asset_outcomes::iteration,
                ::aps_procedure_template_parameters::procedure_asset_outcomes::organization_namespace_id,
                ::aps_procedure_template_parameters::procedure_asset_outcomes::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                variable_namespace_id,
                variable_id,
                step_namespace_id,
                step_id,
                value_kind_id
            ),
            (
                ::aps_procedure_template_parameters::procedure_template_decision_variables::namespace_id,
                ::aps_procedure_template_parameters::procedure_template_decision_variables::id,
                ::aps_procedure_template_parameters::procedure_template_decision_variables::step_namespace_id,
                ::aps_procedure_template_parameters::procedure_template_decision_variables::step_id,
                ::aps_procedure_template_parameters::procedure_template_decision_variables::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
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
    #[diesel(table_name = procedure_asset_outcome_inputs)]
    pub struct ProcedureAssetOutcomeInput {
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run of the outcome.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Deciding step of the outcome.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `flowing_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run's binding the outcome decides.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_id: ::rosetta_uuid::Uuid,
        /// Iteration the outcome ends.
        #[infallible]
        iteration: i64,
        /// Namespace of `variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Decision variable of the step the value was read for.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Kind of the variable's value.
        #[infallible]
        value_kind_id: String,
        /// Value of a number variable.
        number_value: Option<f64>,
        /// Value of a text variable.
        text_value: Option<String>,
        /// Value of a boolean variable.
        #[infallible]
        boolean_value: Option<bool>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_asset_outcome_inputs::number_value>
        for <procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if number_value.partial_cmp(&f64::NEG_INFINITY).is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_asset_outcome_inputs::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if number_value.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_asset_outcome_inputs::number_value::NAME],
                        "number_value < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_asset_outcome_inputs::text_value>
        for <procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(text_value: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if text_value.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_asset_outcome_inputs::text_value::NAME,
                    ),
                );
            }
            if text_value.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_asset_outcome_inputs::text_value::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_asset_outcome_inputs::table>
        for <procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(number_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcome_inputs::number_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcome_inputs::value_kind_id,
                >>::may_get_column_ref(self),
            ) && (*number_value).is_some() != (value_kind_id.as_str() == "number")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_outcome_inputs::number_value::NAME,
                            crate::procedure_asset_outcome_inputs::value_kind_id::NAME,
                        ],
                        "(number_value IS NOT NULL) = (value_kind_id = 'number')",
                    ),
                );
            }
            if let (Some(text_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcome_inputs::text_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcome_inputs::value_kind_id,
                >>::may_get_column_ref(self),
            ) && text_value.as_deref().is_some() != (value_kind_id.as_str() == "text")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_outcome_inputs::text_value::NAME,
                            crate::procedure_asset_outcome_inputs::value_kind_id::NAME,
                        ],
                        "(text_value IS NOT NULL) = (value_kind_id = 'text')",
                    ),
                );
            }
            if let (Some(boolean_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcome_inputs::boolean_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcome_inputs::value_kind_id,
                >>::may_get_column_ref(self),
            ) && (*boolean_value).is_some() != (value_kind_id.as_str() == "boolean")
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_outcome_inputs::boolean_value::NAME,
                            crate::procedure_asset_outcome_inputs::value_kind_id::NAME,
                        ],
                        "(boolean_value IS NOT NULL) = (value_kind_id = 'boolean')",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureAssetOutcomeInput {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureAssetOutcomeInputKey {
            ProcedureAssetOutcomeInputKey {
                parent_procedure_namespace_id: self.parent_procedure_namespace_id,
                parent_procedure_id: self.parent_procedure_id,
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                flowing_binding_namespace_id: self.flowing_binding_namespace_id,
                flowing_binding_id: self.flowing_binding_id,
                iteration: self.iteration,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
                variable_namespace_id: self.variable_namespace_id,
                variable_id: self.variable_id,
            }
        }
        /// Returns the key of the `procedure_asset_outcomes` row that foreign
        /// key `procedure_asset_outcome_inputs (parent_procedure_namespace_id,
        /// parent_procedure_id, step_namespace_id, step_id,
        /// flowing_binding_namespace_id, flowing_binding_id, iteration,
        /// organization_namespace_id, organization_id) REFERENCES
        /// procedure_asset_outcomes (parent_procedure_namespace_id,
        /// parent_procedure_id, step_namespace_id, step_id,
        /// flowing_binding_namespace_id, flowing_binding_id, iteration,
        /// organization_namespace_id, organization_id)` references.
        #[inline]
        #[must_use]
        pub fn procedure_asset_outcome_key(
            &self,
        ) -> ::aps_procedure_template_parameters::ProcedureAssetOutcomeKey {
            ::aps_procedure_template_parameters::ProcedureAssetOutcomeKey {
                parent_procedure_namespace_id: self.parent_procedure_namespace_id,
                parent_procedure_id: self.parent_procedure_id,
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                flowing_binding_namespace_id: self.flowing_binding_namespace_id,
                flowing_binding_id: self.flowing_binding_id,
                iteration: self.iteration,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `procedure_asset_outcome_inputs`.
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
    pub struct ProcedureAssetOutcomeInputKey {
        /// The `parent_procedure_namespace_id` column of the key.
        pub parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_procedure_id` column of the key.
        pub parent_procedure_id: ::rosetta_uuid::Uuid,
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `flowing_binding_namespace_id` column of the key.
        pub flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `flowing_binding_id` column of the key.
        pub flowing_binding_id: ::rosetta_uuid::Uuid,
        /// The `iteration` column of the key.
        pub iteration: i64,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
        /// The `variable_namespace_id` column of the key.
        pub variable_namespace_id: ::rosetta_uuid::Uuid,
        /// The `variable_id` column of the key.
        pub variable_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_asset_outcome_inputs` row from one
    /// key on its builder.
    pub trait SetProcedureAssetOutcomeInputKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureAssetOutcomeInputKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureAssetOutcomeInputKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureAssetOutcomeInputKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_asset_outcome_inputs::table>
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::parent_procedure_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::step_id>
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::flowing_binding_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::iteration>
            + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::organization_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::variable_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::variable_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureAssetOutcomeInputKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            >::set_column(self, key.parent_procedure_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::parent_procedure_id,
            >::set_column(self, key.parent_procedure_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<procedure_asset_outcome_inputs::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            >::set_column(self, key.flowing_binding_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::flowing_binding_id,
            >::set_column(self, key.flowing_binding_id);
            ::diesel_builders::SetColumn::<procedure_asset_outcome_inputs::iteration>::set_column(
                self,
                key.iteration,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::organization_id,
            >::set_column(self, key.organization_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::variable_namespace_id,
            >::set_column(self, key.variable_namespace_id);
            ::diesel_builders::SetColumn::<procedure_asset_outcome_inputs::variable_id>::set_column(
                self,
                key.variable_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_asset_outcome_inputs`
    /// row from one key on its builder.
    pub trait TrySetProcedureAssetOutcomeInputKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetOutcomeInputKey,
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
            key: ProcedureAssetOutcomeInputKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureAssetOutcomeInputKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_asset_outcome_inputs::table,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::parent_procedure_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::step_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_asset_outcome_inputs::step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::flowing_binding_id,
            >
            + ::diesel_builders::TrySetColumn<procedure_asset_outcome_inputs::iteration>
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::organization_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::organization_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::variable_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::variable_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::parent_procedure_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::step_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::flowing_binding_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::iteration,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::organization_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::variable_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::variable_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetOutcomeInputKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            >::try_set_column(self, key.parent_procedure_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::parent_procedure_id,
            >::try_set_column(self, key.parent_procedure_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::step_namespace_id,
            >::try_set_column(self, key.step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::step_id,
            >::try_set_column(self, key.step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            >::try_set_column(self, key.flowing_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::flowing_binding_id,
            >::try_set_column(self, key.flowing_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::iteration,
            >::try_set_column(self, key.iteration)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::organization_id,
            >::try_set_column(self, key.organization_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::variable_namespace_id,
            >::try_set_column(self, key.variable_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::variable_id,
            >::try_set_column(self, key.variable_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureAssetOutcomeInputKey>
        for (
            procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            procedure_asset_outcome_inputs::parent_procedure_id,
            procedure_asset_outcome_inputs::step_namespace_id,
            procedure_asset_outcome_inputs::step_id,
            procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            procedure_asset_outcome_inputs::flowing_binding_id,
            procedure_asset_outcome_inputs::iteration,
            procedure_asset_outcome_inputs::organization_namespace_id,
            procedure_asset_outcome_inputs::organization_id,
            procedure_asset_outcome_inputs::variable_namespace_id,
            procedure_asset_outcome_inputs::variable_id,
        )
    {
        type Output = <(
            procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            procedure_asset_outcome_inputs::parent_procedure_id,
            procedure_asset_outcome_inputs::step_namespace_id,
            procedure_asset_outcome_inputs::step_id,
            procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            procedure_asset_outcome_inputs::flowing_binding_id,
            procedure_asset_outcome_inputs::iteration,
            procedure_asset_outcome_inputs::organization_namespace_id,
            procedure_asset_outcome_inputs::organization_id,
            procedure_asset_outcome_inputs::variable_namespace_id,
            procedure_asset_outcome_inputs::variable_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            i64,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureAssetOutcomeInputKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.parent_procedure_namespace_id,
                    key.parent_procedure_id,
                    key.step_namespace_id,
                    key.step_id,
                    key.flowing_binding_namespace_id,
                    key.flowing_binding_id,
                    key.iteration,
                    key.organization_namespace_id,
                    key.organization_id,
                    key.variable_namespace_id,
                    key.variable_id,
                ),
            )
        }
    }
    /// Sets the `parent_procedure_namespace_id, parent_procedure_id,
    /// step_namespace_id, step_id, flowing_binding_namespace_id,
    /// flowing_binding_id, iteration, organization_namespace_id,
    /// organization_id` columns of a `procedure_asset_outcome_inputs` row from
    /// one key on its builder.
    pub trait SetProcedureAssetOutcomeInputProcedureAssetOutcomeKey: Sized {
        /// Sets `parent_procedure_namespace_id`, `parent_procedure_id`,
        /// `step_namespace_id`, `step_id`, `flowing_binding_namespace_id`,
        /// `flowing_binding_id`, `iteration`, `organization_namespace_id`,
        /// `organization_id` from `key`.
        fn procedure_asset_outcome_key_ref(
            &mut self,
            key: ::aps_procedure_template_parameters::ProcedureAssetOutcomeKey,
        ) -> &mut Self;
        /// Sets `parent_procedure_namespace_id`, `parent_procedure_id`,
        /// `step_namespace_id`, `step_id`, `flowing_binding_namespace_id`,
        /// `flowing_binding_id`, `iteration`, `organization_namespace_id`,
        /// `organization_id` from `key`.
        #[inline]
        #[must_use]
        fn procedure_asset_outcome_key(
            mut self,
            key: ::aps_procedure_template_parameters::ProcedureAssetOutcomeKey,
        ) -> Self {
            self.procedure_asset_outcome_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureAssetOutcomeInputProcedureAssetOutcomeKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::parent_procedure_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::step_id>
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::flowing_binding_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::iteration>
            + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::organization_id>,
    {
        #[inline]
        fn procedure_asset_outcome_key_ref(
            &mut self,
            key: ::aps_procedure_template_parameters::ProcedureAssetOutcomeKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            >::set_column(self, key.parent_procedure_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::parent_procedure_id,
            >::set_column(self, key.parent_procedure_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<procedure_asset_outcome_inputs::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            >::set_column(self, key.flowing_binding_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::flowing_binding_id,
            >::set_column(self, key.flowing_binding_id);
            ::diesel_builders::SetColumn::<procedure_asset_outcome_inputs::iteration>::set_column(
                self,
                key.iteration,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    /// Checks and sets the `parent_procedure_namespace_id, parent_procedure_id,
    /// step_namespace_id, step_id, flowing_binding_namespace_id,
    /// flowing_binding_id, iteration, organization_namespace_id,
    /// organization_id` columns of a `procedure_asset_outcome_inputs` row from
    /// one key on its builder.
    pub trait TrySetProcedureAssetOutcomeInputProcedureAssetOutcomeKey: Sized {
        /// Checks and sets `parent_procedure_namespace_id`,
        /// `parent_procedure_id`, `step_namespace_id`, `step_id`,
        /// `flowing_binding_namespace_id`, `flowing_binding_id`, `iteration`,
        /// `organization_namespace_id`, `organization_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_procedure_asset_outcome_key_ref(
            &mut self,
            key: ::aps_procedure_template_parameters::ProcedureAssetOutcomeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `parent_procedure_namespace_id`,
        /// `parent_procedure_id`, `step_namespace_id`, `step_id`,
        /// `flowing_binding_namespace_id`, `flowing_binding_id`, `iteration`,
        /// `organization_namespace_id`, `organization_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_procedure_asset_outcome_key(
            mut self,
            key: ::aps_procedure_template_parameters::ProcedureAssetOutcomeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_procedure_asset_outcome_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureAssetOutcomeInputProcedureAssetOutcomeKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::parent_procedure_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::step_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_asset_outcome_inputs::step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::flowing_binding_id,
            >
            + ::diesel_builders::TrySetColumn<procedure_asset_outcome_inputs::iteration>
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::organization_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcome_inputs::organization_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::parent_procedure_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::step_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::flowing_binding_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::iteration,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcome_inputs::organization_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_procedure_asset_outcome_key_ref(
            &mut self,
            key: ::aps_procedure_template_parameters::ProcedureAssetOutcomeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            >::try_set_column(self, key.parent_procedure_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::parent_procedure_id,
            >::try_set_column(self, key.parent_procedure_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::step_namespace_id,
            >::try_set_column(self, key.step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::step_id,
            >::try_set_column(self, key.step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            >::try_set_column(self, key.flowing_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::flowing_binding_id,
            >::try_set_column(self, key.flowing_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::iteration,
            >::try_set_column(self, key.iteration)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcome_inputs::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcome_inputs,
        ::aps_procedure_template_parameters::procedure_asset_outcomes
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcome_inputs,
        ::aps_procedure_template_parameters::procedure_template_decision_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcome_inputs,
        ::aps_procedure_templates::procedures
    );
}
pub use procedure_asset_outcome_inputs_model::*;
pub mod procedure_asset_outcomes_model {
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
    /// What became of an asset flowing through a step under a parent run, at
    /// one iteration of the step. `again` sends the asset into the next
    /// iteration of a repeated step, `done` closes the step for it, and
    /// `failed` takes it out of the parent's flow. An outcome decided when a
    /// run completed names that run, and an asset failing outside a run names
    /// none.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = decided_by_id))]
    #[diesel(primary_key(
        parent_procedure_namespace_id,
        parent_procedure_id,
        step_namespace_id,
        step_id,
        flowing_binding_namespace_id,
        flowing_binding_id,
        iteration,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(
        foreign_key(
            (outcome_id),
            (::aps_procedure_template_parameters::asset_outcome_kinds::id)
        )
    )]
    #[table_model(
        foreign_key(
            (proposed_outcome_id),
            (::aps_procedure_template_parameters::asset_outcome_kinds::id)
        )
    )]
    #[table_model(foreign_key((decided_by_id), (::aps_users::users::id)))]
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
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id,
                ::aps_procedure_templates::procedures::procedure_template_namespace_id,
                ::aps_procedure_templates::procedures::procedure_template_id,
                ::aps_procedure_templates::procedures::organization_namespace_id,
                ::aps_procedure_templates::procedures::organization_id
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
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id,
                ::aps_procedure_templates::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                flowing_binding_namespace_id,
                flowing_binding_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_assets::procedure_assets::namespace_id,
                ::aps_assets::procedure_assets::id,
                ::aps_assets::procedure_assets::procedure_namespace_id,
                ::aps_assets::procedure_assets::procedure_id,
                ::aps_assets::procedure_assets::organization_namespace_id,
                ::aps_assets::procedure_assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                run_namespace_id,
                run_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id,
                ::aps_procedure_templates::procedures::parent_procedure_namespace_id,
                ::aps_procedure_templates::procedures::parent_procedure_id,
                ::aps_procedure_templates::procedures::organization_namespace_id,
                ::aps_procedure_templates::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                decided_by_installation_namespace_id,
                decided_by_installation_id
            ),
            (
                ::aps_users::app_installations::organization_namespace_id,
                ::aps_users::app_installations::organization_id,
                ::aps_users::app_installations::namespace_id,
                ::aps_users::app_installations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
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
    #[diesel(table_name = procedure_asset_outcomes)]
    pub struct ProcedureAssetOutcome {
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run the asset flows through.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step of the parent's template the asset flows through.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `flowing_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run's binding of the asset in the step's flow slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_id: ::rosetta_uuid::Uuid,
        /// Iteration of the step the outcome ends.
        iteration: i64,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// `again`, `done` or `failed`.
        #[infallible]
        outcome_id: String,
        /// Namespace of `run_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Completed run of the step whose assets the outcome decides.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_id: Option<::rosetta_uuid::Uuid>,
        /// Outcome the step's decision expression proposed on the device.
        #[infallible]
        proposed_outcome_id: Option<String>,
        /// Why the performer decided otherwise than the proposal.
        override_reason: Option<String>,
        /// Free-text note, the reason of a failure.
        note: Option<String>,
        /// connetto user who decided.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `decided_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// App installation that decided.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the outcome was decided, by the clock of the device that
        /// recorded it, under the same bound as a procedure's times.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        decided_at: ::rosetta_utc::TimestampUTC,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_asset_outcomes::iteration>
        for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(iteration: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if iteration < &1i64 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::procedure_asset_outcomes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_asset_outcomes::iteration::NAME,
                        1f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_asset_outcomes::override_reason>
        for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(override_reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if override_reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_asset_outcomes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_asset_outcomes::override_reason::NAME,
                    ),
                );
            }
            if override_reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_asset_outcomes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_asset_outcomes::override_reason::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_asset_outcomes::note>
        for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(note: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if note.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_asset_outcomes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_asset_outcomes::note::NAME,
                    ),
                );
            }
            if note.chars().count() > 65536usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_asset_outcomes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_asset_outcomes::note::NAME,
                        65536usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_asset_outcomes::decided_at>
        for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(decided_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *decided_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcomes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_asset_outcomes::decided_at::NAME],
                        "decided_at <= now() + INTERVAL '5 minutes'",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_asset_outcomes::table>
        for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(outcome_id), Some(note)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::outcome_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::note,
                >>::may_get_column_ref(self),
            )
                && (match (
                    Some(outcome_id.as_str() != "failed"),
                    match (
                        Some(note.as_deref().is_some()),
                        {
                            static PATTERN: ::std::sync::LazyLock<::regex::Regex> = ::std::sync::LazyLock::new(||
                            {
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
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcomes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_outcomes::outcome_id::NAME,
                            crate::procedure_asset_outcomes::note::NAME,
                        ],
                        "outcome_id <> 'failed' OR (note IS NOT NULL AND (note ~ '[^[:space:]]'))",
                    ),
                );
            }
            if let (Some(outcome_id), Some(run_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::outcome_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::run_id,
                >>::may_get_column_ref(self),
            ) && !((outcome_id.as_str() == "failed") || (*run_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcomes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_outcomes::outcome_id::NAME,
                            crate::procedure_asset_outcomes::run_id::NAME,
                        ],
                        "outcome_id = 'failed' OR run_id IS NOT NULL",
                    ),
                );
            }
            if let (
                Some(proposed_outcome_id),
                Some(outcome_id),
                Some(override_reason),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::proposed_outcome_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::outcome_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::override_reason,
                >>::may_get_column_ref(self),
            )
                && (match (
                    proposed_outcome_id
                        .as_deref()
                        .zip(Some(outcome_id.as_str()))
                        .map(|(left, right)| left == right),
                    match (
                        Some(override_reason.as_deref().is_some()),
                        {
                            static PATTERN: ::std::sync::LazyLock<::regex::Regex> = ::std::sync::LazyLock::new(||
                            {
                                ::regex::Regex::new(
                                        "[\0-\u{8}\u{e}-\u{1f}!-\u{84}\u{86}-\u{9f}¡-ᙿᚁ-\u{1fff}\u{200b}-‧\u{202a}-\u{202e}‰-⁞\u{2060}-⿿、-\u{10ffff}]",
                                    )
                                    .expect(
                                        "synql compiled the pattern when generating this crate",
                                    )
                            });
                            override_reason.as_deref().map(|text| PATTERN.is_match(text))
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
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcomes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_outcomes::proposed_outcome_id::NAME,
                            crate::procedure_asset_outcomes::outcome_id::NAME,
                            crate::procedure_asset_outcomes::override_reason::NAME,
                        ],
                        "proposed_outcome_id = outcome_id OR (override_reason IS NOT NULL AND (override_reason ~ '[^[:space:]]'))",
                    ),
                );
            }
            if let (Some(run_namespace_id), Some(run_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::run_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::run_id,
                >>::may_get_column_ref(self),
            ) && (*run_namespace_id).is_none() != (*run_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcomes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_outcomes::run_namespace_id::NAME,
                            crate::procedure_asset_outcomes::run_id::NAME,
                        ],
                        "(run_namespace_id IS NULL) = (run_id IS NULL)",
                    ),
                );
            }
            if let (Some(decided_by_installation_namespace_id), Some(decided_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::decided_by_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::decided_by_installation_id,
                >>::may_get_column_ref(self),
            ) && (*decided_by_installation_namespace_id).is_none()
                != (*decided_by_installation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcomes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_outcomes::decided_by_installation_namespace_id::NAME,
                            crate::procedure_asset_outcomes::decided_by_installation_id::NAME,
                        ],
                        "(decided_by_installation_namespace_id IS NULL) = (decided_by_installation_id IS NULL)",
                    ),
                );
            }
            if let (Some(decided_by_id), Some(decided_by_installation_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_asset_outcomes::decided_by_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_asset_outcomes::decided_by_installation_id,
                    >>::may_get_column_ref(self),
                )
                && (*decided_by_id).is_some() == (*decided_by_installation_id).is_some()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcomes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_asset_outcomes::decided_by_id::NAME,
                            crate::procedure_asset_outcomes::decided_by_installation_id::NAME,
                        ],
                        "(decided_by_id IS NOT NULL) <> (decided_by_installation_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureAssetOutcome {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureAssetOutcomeKey {
            ProcedureAssetOutcomeKey {
                parent_procedure_namespace_id: self.parent_procedure_namespace_id,
                parent_procedure_id: self.parent_procedure_id,
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                flowing_binding_namespace_id: self.flowing_binding_namespace_id,
                flowing_binding_id: self.flowing_binding_id,
                iteration: self.iteration,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `procedure_asset_outcomes`.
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
    pub struct ProcedureAssetOutcomeKey {
        /// The `parent_procedure_namespace_id` column of the key.
        pub parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_procedure_id` column of the key.
        pub parent_procedure_id: ::rosetta_uuid::Uuid,
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `flowing_binding_namespace_id` column of the key.
        pub flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `flowing_binding_id` column of the key.
        pub flowing_binding_id: ::rosetta_uuid::Uuid,
        /// The `iteration` column of the key.
        pub iteration: i64,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_asset_outcomes` row from one key on
    /// its builder.
    pub trait SetProcedureAssetOutcomeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureAssetOutcomeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureAssetOutcomeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureAssetOutcomeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_asset_outcomes::table>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::parent_procedure_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::parent_procedure_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::step_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::flowing_binding_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::flowing_binding_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::iteration>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureAssetOutcomeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::parent_procedure_namespace_id,
            >::set_column(self, key.parent_procedure_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::parent_procedure_id,
            >::set_column(self, key.parent_procedure_id);
            ::diesel_builders::SetColumn::<procedure_asset_outcomes::step_namespace_id>::set_column(
                self,
                key.step_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_asset_outcomes::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::flowing_binding_namespace_id,
            >::set_column(self, key.flowing_binding_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::flowing_binding_id,
            >::set_column(self, key.flowing_binding_id);
            ::diesel_builders::SetColumn::<procedure_asset_outcomes::iteration>::set_column(
                self,
                key.iteration,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<procedure_asset_outcomes::organization_id>::set_column(
                self,
                key.organization_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_asset_outcomes` row from
    /// one key on its builder.
    pub trait TrySetProcedureAssetOutcomeKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetOutcomeKey,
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
            key: ProcedureAssetOutcomeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureAssetOutcomeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_asset_outcomes::table>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::parent_procedure_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::parent_procedure_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::step_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::step_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::flowing_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::flowing_binding_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::iteration>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcomes::parent_procedure_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcomes::parent_procedure_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_asset_outcomes::step_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_asset_outcomes::step_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcomes::flowing_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcomes::flowing_binding_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_asset_outcomes::iteration>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcomes::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_asset_outcomes::organization_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetOutcomeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::parent_procedure_namespace_id,
            >::try_set_column(self, key.parent_procedure_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::parent_procedure_id,
            >::try_set_column(self, key.parent_procedure_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::step_namespace_id,
            >::try_set_column(self, key.step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_asset_outcomes::step_id>::try_set_column(
                self,
                key.step_id,
            )?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::flowing_binding_namespace_id,
            >::try_set_column(self, key.flowing_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::flowing_binding_id,
            >::try_set_column(self, key.flowing_binding_id)?;
            ::diesel_builders::TrySetColumn::<procedure_asset_outcomes::iteration>::try_set_column(
                self,
                key.iteration,
            )?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureAssetOutcomeKey>
        for (
            procedure_asset_outcomes::parent_procedure_namespace_id,
            procedure_asset_outcomes::parent_procedure_id,
            procedure_asset_outcomes::step_namespace_id,
            procedure_asset_outcomes::step_id,
            procedure_asset_outcomes::flowing_binding_namespace_id,
            procedure_asset_outcomes::flowing_binding_id,
            procedure_asset_outcomes::iteration,
            procedure_asset_outcomes::organization_namespace_id,
            procedure_asset_outcomes::organization_id,
        )
    {
        type Output = <(
            procedure_asset_outcomes::parent_procedure_namespace_id,
            procedure_asset_outcomes::parent_procedure_id,
            procedure_asset_outcomes::step_namespace_id,
            procedure_asset_outcomes::step_id,
            procedure_asset_outcomes::flowing_binding_namespace_id,
            procedure_asset_outcomes::flowing_binding_id,
            procedure_asset_outcomes::iteration,
            procedure_asset_outcomes::organization_namespace_id,
            procedure_asset_outcomes::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            i64,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureAssetOutcomeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.parent_procedure_namespace_id,
                    key.parent_procedure_id,
                    key.step_namespace_id,
                    key.step_id,
                    key.flowing_binding_namespace_id,
                    key.flowing_binding_id,
                    key.iteration,
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_users::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_procedure_template_parameters::asset_outcome_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_assets::procedure_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_procedure_templates::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_asset_outcomes, ::aps_users::users);
}
pub use procedure_asset_outcomes_model::*;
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
                ::aps_procedure_template_parameters::procedure_template_parameters::namespace_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::id,
                ::aps_procedure_template_parameters::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::procedure_template_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::value_kind_id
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
        /// Value the run was instructed to use for a number parameter, its
        /// parent's step parameter, else the template default. The recording
        /// device sends it and the server checks it.
        instructed_number_value: Option<f64>,
        /// Value the run was instructed to use for a text parameter.
        instructed_text_value: Option<String>,
        /// Value the run was instructed to use for a boolean parameter.
        #[infallible]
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
            if number_value.partial_cmp(&f64::NEG_INFINITY).is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_parameter_values::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if number_value.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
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
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::instructed_number_value>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(instructed_number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if instructed_number_value
                .partial_cmp(&f64::NEG_INFINITY)
                .is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::instructed_number_value::NAME,
                        ],
                        "instructed_number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if instructed_number_value
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::instructed_number_value::NAME,
                        ],
                        "instructed_number_value < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::instructed_text_value>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(instructed_text_value: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if instructed_text_value.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_parameter_values::instructed_text_value::NAME,
                    ),
                );
            }
            if instructed_text_value.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_parameter_values::instructed_text_value::NAME,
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
            if let (Some(number_value), Some(value_kind_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::number_value,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::value_kind_id,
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
                        "(number_value IS NOT NULL) = (value_kind_id = 'number')",
                    ),
                );
            }
            if let (Some(text_value), Some(value_kind_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::text_value,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::value_kind_id,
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
                        "(text_value IS NOT NULL) = (value_kind_id = 'text')",
                    ),
                );
            }
            if let (Some(boolean_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::boolean_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::value_kind_id,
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
                        "(boolean_value IS NOT NULL) = (value_kind_id = 'boolean')",
                    ),
                );
            }
            if let (Some(instructed_number_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::instructed_number_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::value_kind_id,
                >>::may_get_column_ref(self),
            ) && !((*instructed_number_value).is_none() || (value_kind_id.as_str() == "number"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::instructed_number_value::NAME,
                            crate::procedure_parameter_values::value_kind_id::NAME,
                        ],
                        "instructed_number_value IS NULL OR value_kind_id = 'number'",
                    ),
                );
            }
            if let (Some(instructed_text_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::instructed_text_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::value_kind_id,
                >>::may_get_column_ref(self),
            ) && !(instructed_text_value.as_deref().is_none()
                || (value_kind_id.as_str() == "text"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::instructed_text_value::NAME,
                            crate::procedure_parameter_values::value_kind_id::NAME,
                        ],
                        "instructed_text_value IS NULL OR value_kind_id = 'text'",
                    ),
                );
            }
            if let (Some(instructed_boolean_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::instructed_boolean_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::value_kind_id,
                >>::may_get_column_ref(self),
            ) && !((*instructed_boolean_value).is_none()
                || (value_kind_id.as_str() == "boolean"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_parameter_values::instructed_boolean_value::NAME,
                            crate::procedure_parameter_values::value_kind_id::NAME,
                        ],
                        "instructed_boolean_value IS NULL OR value_kind_id = 'boolean'",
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
        ::aps_procedure_template_parameters::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_parameter_values,
        ::aps_procedure_templates::procedures
    );
}
pub use procedure_parameter_values_model::*;
pub mod procedure_template_decision_variables_model {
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
    /// A named reading of a source step used by a deciding step's expressions.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(
            aps_procedure_template_parameters::ParameterValueKind,
            foreign_key = value_kind_id
        )
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (value_kind_id),
            (::aps_procedure_template_parameters::parameter_value_kinds::id)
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
                source_slot_namespace_id,
                source_slot_id,
                source_template_namespace_id,
                source_template_id,
                source_template_organization_namespace_id,
                source_template_organization_id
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
    #[table_model(
        foreign_key(
            (
                source_step_namespace_id,
                source_step_id,
                parent_template_namespace_id,
                parent_template_id,
                source_slot_namespace_id,
                source_slot_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_slot_bindings::step_namespace_id,
                ::aps_procedure_templates::procedure_template_slot_bindings::step_id,
                ::aps_procedure_templates::procedure_template_slot_bindings::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slot_bindings::parent_template_id,
                ::aps_procedure_templates::procedure_template_slot_bindings::child_slot_namespace_id,
                ::aps_procedure_templates::procedure_template_slot_bindings::child_slot_id,
                ::aps_procedure_templates::procedure_template_slot_bindings::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slot_bindings::organization_id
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
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id,
                ::aps_procedure_templates::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                source_step_namespace_id,
                source_step_id,
                parent_template_namespace_id,
                parent_template_id,
                source_template_namespace_id,
                source_template_id,
                organization_namespace_id,
                organization_id,
                source_template_organization_namespace_id,
                source_template_organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::step_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parameter_namespace_id,
                parameter_id,
                source_template_namespace_id,
                source_template_id,
                value_kind_id,
                source_template_organization_namespace_id,
                source_template_organization_id
            ),
            (
                ::aps_procedure_template_parameters::procedure_template_parameters::namespace_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::id,
                ::aps_procedure_template_parameters::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::procedure_template_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::value_kind_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::organization_namespace_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::organization_id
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
    #[diesel(table_name = procedure_template_decision_variables)]
    pub struct ProcedureTemplateDecisionVariable {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the variable.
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
        /// Step whose decisions read the variable.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template both steps belong to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Name the expressions use, unique within the step.
        name: String,
        /// Kind of the source value.
        #[infallible]
        value_kind_id: String,
        /// Namespace of `source_step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step whose run records the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative of the source step supplying the reading.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `source_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `source_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_template_organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parameter_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parameter whose recorded value the variable reads.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_id: Option<::rosetta_uuid::Uuid>,
        /// Column of the source alternative's run.
        reading_column_name: Option<String>,
        /// Namespace of `source_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Slot whose bound asset supplies the property.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_slot_id: Option<::rosetta_uuid::Uuid>,
        /// Column of the bound asset.
        asset_column_name: Option<String>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_decision_variables::step_namespace_id,
        procedure_template_decision_variables::step_id,
        procedure_template_decision_variables::parent_template_namespace_id,
        procedure_template_decision_variables::parent_template_id,
        procedure_template_decision_variables::name,
        procedure_template_decision_variables::organization_namespace_id,
        procedure_template_decision_variables::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_decision_variables::namespace_id,
        procedure_template_decision_variables::id,
        procedure_template_decision_variables::step_namespace_id,
        procedure_template_decision_variables::step_id,
        procedure_template_decision_variables::value_kind_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_decision_variables::name>
        for <procedure_template_decision_variables::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                static PATTERN: ::std::sync::LazyLock<::regex::Regex> =
                    ::std::sync::LazyLock::new(|| {
                        ::regex::Regex::new("(?:\\A[_a-z][0-9_a-z]*\\z)")
                            .expect("synql compiled the pattern when generating this crate")
                    });
                PATTERN.is_match(name.as_str())
            }) {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_decision_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_decision_variables::name::NAME],
                        "name ~ '^[a-z_][a-z0-9_]*$'",
                    ),
                );
            }
            if name.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_decision_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_decision_variables::name::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::ValidateColumn<
            procedure_template_decision_variables::reading_column_name,
        >
        for <procedure_template_decision_variables::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reading_column_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                static PATTERN: ::std::sync::LazyLock<::regex::Regex> =
                    ::std::sync::LazyLock::new(|| {
                        ::regex::Regex::new("(?:\\A[_a-z][0-9_a-z]*\\z)")
                            .expect("synql compiled the pattern when generating this crate")
                    });
                PATTERN.is_match(reading_column_name.as_str())
            }) {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_decision_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_decision_variables::reading_column_name::NAME,
                        ],
                        "reading_column_name ~ '^[a-z_][a-z0-9_]*$'",
                    ),
                );
            }
            if reading_column_name.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_decision_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_decision_variables::reading_column_name::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_decision_variables::asset_column_name>
        for <procedure_template_decision_variables::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(asset_column_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                static PATTERN: ::std::sync::LazyLock<::regex::Regex> =
                    ::std::sync::LazyLock::new(|| {
                        ::regex::Regex::new("(?:\\A[_a-z][0-9_a-z]*\\z)")
                            .expect("synql compiled the pattern when generating this crate")
                    });
                PATTERN.is_match(asset_column_name.as_str())
            }) {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_decision_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_decision_variables::asset_column_name::NAME,
                        ],
                        "asset_column_name ~ '^[a-z_][a-z0-9_]*$'",
                    ),
                );
            }
            if asset_column_name.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_decision_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_decision_variables::asset_column_name::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_decision_variables::table>
        for <procedure_template_decision_variables::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(parameter_namespace_id), Some(parameter_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_decision_variables::parameter_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_decision_variables::parameter_id,
                >>::may_get_column_ref(self),
            ) && (*parameter_namespace_id).is_none() != (*parameter_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_decision_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_decision_variables::parameter_namespace_id::NAME,
                            crate::procedure_template_decision_variables::parameter_id::NAME,
                        ],
                        "(parameter_namespace_id IS NULL) = (parameter_id IS NULL)",
                    ),
                );
            }
            if let (Some(source_slot_namespace_id), Some(source_slot_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_decision_variables::source_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_decision_variables::source_slot_id,
                >>::may_get_column_ref(self),
            ) && (*source_slot_namespace_id).is_none() != (*source_slot_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_decision_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_decision_variables::source_slot_namespace_id::NAME,
                            crate::procedure_template_decision_variables::source_slot_id::NAME,
                        ],
                        "(source_slot_namespace_id IS NULL) = (source_slot_id IS NULL)",
                    ),
                );
            }
            if let (Some(source_slot_id), Some(asset_column_name)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_decision_variables::source_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_decision_variables::asset_column_name,
                >>::may_get_column_ref(self),
            ) && (*source_slot_id).is_none() != asset_column_name.as_deref().is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_decision_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_decision_variables::source_slot_id::NAME,
                            crate::procedure_template_decision_variables::asset_column_name::NAME,
                        ],
                        "(source_slot_id IS NULL) = (asset_column_name IS NULL)",
                    ),
                );
            }
            if let (Some(parameter_id), Some(reading_column_name), Some(asset_column_name)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_decision_variables::parameter_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_decision_variables::reading_column_name,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_decision_variables::asset_column_name,
                >>::may_get_column_ref(self),
            ) && !(((((*parameter_id).is_some() && reading_column_name.as_deref().is_none())
                && asset_column_name.as_deref().is_none())
                || (((*parameter_id).is_none() && reading_column_name.as_deref().is_some())
                    && asset_column_name.as_deref().is_none()))
                || (((*parameter_id).is_none() && reading_column_name.as_deref().is_none())
                    && asset_column_name.as_deref().is_some()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_decision_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_decision_variables::parameter_id::NAME,
                            crate::procedure_template_decision_variables::reading_column_name::NAME,
                            crate::procedure_template_decision_variables::asset_column_name::NAME,
                        ],
                        "(parameter_id IS NOT NULL AND reading_column_name IS NULL AND asset_column_name IS NULL) OR (parameter_id IS NULL AND reading_column_name IS NOT NULL AND asset_column_name IS NULL) OR (parameter_id IS NULL AND reading_column_name IS NULL AND asset_column_name IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateDecisionVariable {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateDecisionVariableKey {
            ProcedureTemplateDecisionVariableKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_template_slot_bindings` row that
        /// foreign key `procedure_template_decision_variables
        /// (source_step_namespace_id, source_step_id,
        /// parent_template_namespace_id, parent_template_id,
        /// source_slot_namespace_id, source_slot_id, organization_namespace_id,
        /// organization_id) REFERENCES procedure_template_slot_bindings
        /// (step_namespace_id, step_id, parent_template_namespace_id,
        /// parent_template_id, child_slot_namespace_id, child_slot_id,
        /// organization_namespace_id, organization_id)` references, or `None`
        /// while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn procedure_template_slot_binding_key(
            &self,
        ) -> Option<::aps_procedure_templates::ProcedureTemplateSlotBindingKey> {
            Some(::aps_procedure_templates::ProcedureTemplateSlotBindingKey {
                step_namespace_id: self.source_step_namespace_id,
                step_id: self.source_step_id,
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                child_slot_namespace_id: self.source_slot_namespace_id?,
                child_slot_id: self.source_slot_id?,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            })
        }
    }
    /// The primary key of a row of `procedure_template_decision_variables`.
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
    pub struct ProcedureTemplateDecisionVariableKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_decision_variables` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateDecisionVariableKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateDecisionVariableKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateDecisionVariableKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateDecisionVariableKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_decision_variables::table>
            + ::diesel_builders::SetColumn<procedure_template_decision_variables::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_decision_variables::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateDecisionVariableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_decision_variables::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_decision_variables::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_decision_variables` row from one key on its builder.
    pub trait TrySetProcedureTemplateDecisionVariableKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateDecisionVariableKey,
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
            key: ProcedureTemplateDecisionVariableKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateDecisionVariableKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_decision_variables::table>
            + ::diesel_builders::TrySetColumn<procedure_template_decision_variables::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_decision_variables::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_decision_variables::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_decision_variables::id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateDecisionVariableKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_decision_variables::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_decision_variables::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateDecisionVariableKey>
        for (
            procedure_template_decision_variables::namespace_id,
            procedure_template_decision_variables::id,
        )
    {
        type Output =
            <(
                procedure_template_decision_variables::namespace_id,
                procedure_template_decision_variables::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateDecisionVariableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `source_step_namespace_id, source_step_id,
    /// parent_template_namespace_id, parent_template_id,
    /// source_slot_namespace_id, source_slot_id, organization_namespace_id,
    /// organization_id` columns of a `procedure_template_decision_variables`
    /// row from one key on its builder.
    pub trait SetProcedureTemplateDecisionVariableProcedureTemplateSlotBindingKey: Sized {
        /// Sets `source_step_namespace_id`, `source_step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `source_slot_namespace_id`, `source_slot_id`,
        /// `organization_namespace_id`, `organization_id` from `key`.
        fn procedure_template_slot_binding_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateSlotBindingKey,
        ) -> &mut Self;
        /// Sets `source_step_namespace_id`, `source_step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `source_slot_namespace_id`, `source_slot_id`,
        /// `organization_namespace_id`, `organization_id` from `key`.
        #[inline]
        #[must_use]
        fn procedure_template_slot_binding_key(
            mut self,
            key: ::aps_procedure_templates::ProcedureTemplateSlotBindingKey,
        ) -> Self {
            self.procedure_template_slot_binding_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateDecisionVariableProcedureTemplateSlotBindingKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_decision_variables::source_step_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_decision_variables::source_step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_decision_variables::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_decision_variables::parent_template_id>
            + ::diesel_builders::SetColumn<
                procedure_template_decision_variables::source_slot_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_decision_variables::source_slot_id>
            + ::diesel_builders::SetColumn<
                procedure_template_decision_variables::organization_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_decision_variables::organization_id>,
    {
        #[inline]
        fn procedure_template_slot_binding_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateSlotBindingKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_decision_variables::source_step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_decision_variables::source_step_id,
            >::set_column(self, key.step_id);
            ::diesel_builders::SetColumn::<
                procedure_template_decision_variables::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_decision_variables::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_decision_variables::source_slot_namespace_id,
            >::set_column(self, key.child_slot_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_decision_variables::source_slot_id,
            >::set_column(self, key.child_slot_id);
            ::diesel_builders::SetColumn::<
                procedure_template_decision_variables::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_decision_variables::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    /// Checks and sets the `source_step_namespace_id, source_step_id,
    /// parent_template_namespace_id, parent_template_id,
    /// source_slot_namespace_id, source_slot_id, organization_namespace_id,
    /// organization_id` columns of a `procedure_template_decision_variables`
    /// row from one key on its builder.
    pub trait TrySetProcedureTemplateDecisionVariableProcedureTemplateSlotBindingKey:
        Sized
    {
        /// Checks and sets `source_step_namespace_id`, `source_step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `source_slot_namespace_id`, `source_slot_id`,
        /// `organization_namespace_id`, `organization_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_procedure_template_slot_binding_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateSlotBindingKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `source_step_namespace_id`, `source_step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `source_slot_namespace_id`, `source_slot_id`,
        /// `organization_namespace_id`, `organization_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_procedure_template_slot_binding_key(
            mut self,
            key: ::aps_procedure_templates::ProcedureTemplateSlotBindingKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_procedure_template_slot_binding_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateDecisionVariableProcedureTemplateSlotBindingKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::source_step_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_decision_variables::source_step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::parent_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::parent_template_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::source_slot_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_decision_variables::source_slot_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::organization_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_decision_variables::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_decision_variables::source_step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_decision_variables::source_step_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_decision_variables::parent_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_decision_variables::parent_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_decision_variables::source_slot_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_decision_variables::source_slot_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_decision_variables::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_decision_variables::organization_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_procedure_template_slot_binding_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateSlotBindingKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_decision_variables::source_step_namespace_id,
            >::try_set_column(self, key.step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_decision_variables::source_step_id,
            >::try_set_column(self, key.step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_decision_variables::parent_template_namespace_id,
            >::try_set_column(self, key.parent_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_decision_variables::parent_template_id,
            >::try_set_column(self, key.parent_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_decision_variables::source_slot_namespace_id,
            >::try_set_column(self, key.child_slot_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_decision_variables::source_slot_id,
            >::try_set_column(self, key.child_slot_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_decision_variables::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_decision_variables::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables,
        ::aps_procedure_template_parameters::parameter_value_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables,
        ::aps_procedure_template_parameters::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables,
        ::aps_procedure_templates::procedure_template_slot_bindings
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables,
        ::aps_procedure_templates::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables,
        ::aps_procedure_templates::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_decision_variables_model::*;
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
            aps_procedure_template_parameters::ParameterValueKind,
            foreign_key = value_kind_id
        )
    )]
    #[diesel(
        belongs_to(
            aps_procedure_template_parameters::QuantityKind,
            foreign_key = quantity_kind_id
        )
    )]
    #[diesel(
        belongs_to(
            aps_procedure_template_parameters::RangeEnforcement,
            foreign_key = range_enforcement_id
        )
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (value_kind_id),
            (::aps_procedure_template_parameters::parameter_value_kinds::id)
        )
    )]
    #[table_model(
        foreign_key(
            (quantity_kind_id),
            (::aps_procedure_template_parameters::quantity_kinds::id)
        )
    )]
    #[table_model(
        foreign_key(
            (range_enforcement_id),
            (::aps_procedure_template_parameters::range_enforcements::id)
        )
    )]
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
        /// Whether a completed procedure still accepts the value, which arrives
        /// after the run, as a laboratory result does.
        #[table_model(database_default)]
        #[infallible]
        fillable_after_close: bool,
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
        /// How the range binds a run, `strict` or `guideline`. A value outside
        /// a strict range needs its reason before the run completes, and one
        /// outside a guideline range is a deviation.
        #[table_model(database_default)]
        #[infallible]
        range_enforcement_id: String,
        /// Percentage of the instructed value by which a recorded number may
        /// differ from it before the run records a deviation. Without one, any
        /// difference is a deviation.
        tolerance_percentage: Option<f64>,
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
            if default_number
                .partial_cmp(&f64::NEG_INFINITY)
                .is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::default_number::NAME],
                        "default_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if default_number.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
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
            if minimum_number
                .partial_cmp(&f64::NEG_INFINITY)
                .is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::minimum_number::NAME],
                        "minimum_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if minimum_number.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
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
            if maximum_number
                .partial_cmp(&f64::NEG_INFINITY)
                .is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::maximum_number::NAME],
                        "maximum_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if maximum_number.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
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
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::tolerance_percentage>
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if tolerance_percentage > &100f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::tolerance_percentage::NAME,
                        100f64,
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
            if let (Some(quantity_kind_id), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::quantity_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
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
                        "(quantity_kind_id IS NOT NULL) = (value_kind_id = 'number')",
                    ),
                );
            }
            if let (Some(range_enforcement_id), Some(minimum_number), Some(maximum_number)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::range_enforcement_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::minimum_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::maximum_number,
                >>::may_get_column_ref(self),
            ) && !(((range_enforcement_id.as_str() == "guideline")
                || (*minimum_number).is_some())
                || (*maximum_number).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::range_enforcement_id::NAME,
                            crate::procedure_template_parameters::minimum_number::NAME,
                            crate::procedure_template_parameters::maximum_number::NAME,
                        ],
                        "range_enforcement_id = 'guideline' OR minimum_number IS NOT NULL OR maximum_number IS NOT NULL",
                    ),
                );
            }
            if let (Some(tolerance_percentage), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::tolerance_percentage,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
            ) && !((*tolerance_percentage).is_none() || (value_kind_id.as_str() == "number"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_parameters::tolerance_percentage::NAME,
                            crate::procedure_template_parameters::value_kind_id::NAME,
                        ],
                        "tolerance_percentage IS NULL OR value_kind_id = 'number'",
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
                        "value_kind_id = 'number' OR (minimum_number IS NULL AND maximum_number IS NULL)",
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
                maximum_number
                    .as_ref()
                    .is_some_and(|maximum_number| minimum_number > maximum_number)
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
                    minimum_number
                        .as_ref()
                        .is_some_and(|minimum_number| default_number < minimum_number)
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
                    maximum_number
                        .as_ref()
                        .is_some_and(|maximum_number| default_number > maximum_number)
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
            if let (Some(default_number), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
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
                        "default_number IS NULL OR value_kind_id = 'number'",
                    ),
                );
            }
            if let (Some(default_text), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_text,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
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
                        "default_text IS NULL OR value_kind_id = 'text'",
                    ),
                );
            }
            if let (Some(default_boolean), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_boolean,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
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
                        "default_boolean IS NULL OR value_kind_id = 'boolean'",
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
        ::aps_procedure_template_parameters::parameter_value_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_procedure_template_parameters::quantity_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_procedure_template_parameters::range_enforcements
    );
}
pub use procedure_template_parameters_model::*;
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
    /// The value a parent template fixes for a parameter of a step
    /// alternative's child template, replacing the child's default in that
    /// step.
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
                ::aps_procedure_templates::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::step_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_organization_id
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
                ::aps_procedure_template_parameters::procedure_template_parameters::namespace_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::id,
                ::aps_procedure_template_parameters::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::procedure_template_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::value_kind_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::organization_namespace_id,
                ::aps_procedure_template_parameters::procedure_template_parameters::organization_id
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
        /// Alternative of the step declaring the parameter.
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
            if number_value.partial_cmp(&f64::NEG_INFINITY).is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_step_parameters::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if number_value.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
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
            if let (Some(number_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::number_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::value_kind_id,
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
                        "(number_value IS NOT NULL) = (value_kind_id = 'number')",
                    ),
                );
            }
            if let (Some(text_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::text_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::value_kind_id,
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
                        "(text_value IS NOT NULL) = (value_kind_id = 'text')",
                    ),
                );
            }
            if let (Some(boolean_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::boolean_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::value_kind_id,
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
                        "(boolean_value IS NOT NULL) = (value_kind_id = 'boolean')",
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
        ::aps_procedure_template_parameters::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_procedure_templates::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_step_parameters_model::*;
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
pub mod range_enforcements_model {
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
    /// How a number parameter's range binds a run. A value outside a `strict`
    /// range needs its reason before the run completes, and one outside a
    /// `guideline` range is a deviation.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = range_enforcements)]
    pub struct RangeEnforcement {
        /// Enforcement name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<range_enforcements::id>
        for <range_enforcements::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::range_enforcements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::range_enforcements::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::range_enforcements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::range_enforcements::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use range_enforcements_model::*;
