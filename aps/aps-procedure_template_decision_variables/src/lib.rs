#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_template_decision_variables;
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
        variable_id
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
                ::aps_procedure_template_decision_variables::procedure_asset_choices::run_namespace_id,
                ::aps_procedure_template_decision_variables::procedure_asset_choices::run_id,
                ::aps_procedure_template_decision_variables::procedure_asset_choices::flowing_binding_namespace_id,
                ::aps_procedure_template_decision_variables::procedure_asset_choices::flowing_binding_id,
                ::aps_procedure_template_decision_variables::procedure_asset_choices::step_namespace_id,
                ::aps_procedure_template_decision_variables::procedure_asset_choices::step_id,
                ::aps_procedure_template_decision_variables::procedure_asset_choices::organization_namespace_id,
                ::aps_procedure_template_decision_variables::procedure_asset_choices::organization_id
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
                ::aps_procedure_template_decision_variables::procedure_template_decision_variables::namespace_id,
                ::aps_procedure_template_decision_variables::procedure_template_decision_variables::id,
                ::aps_procedure_template_decision_variables::procedure_template_decision_variables::step_namespace_id,
                ::aps_procedure_template_decision_variables::procedure_template_decision_variables::step_id,
                ::aps_procedure_template_decision_variables::procedure_template_decision_variables::value_kind_id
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
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::archived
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
            + ::diesel_builders::SetColumn<procedure_asset_choice_inputs::variable_id>,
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
            + ::diesel_builders::TrySetColumn<procedure_asset_choice_inputs::variable_id>,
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
        )
    {
        type Output = <(
            procedure_asset_choice_inputs::run_namespace_id,
            procedure_asset_choice_inputs::run_id,
            procedure_asset_choice_inputs::flowing_binding_namespace_id,
            procedure_asset_choice_inputs::flowing_binding_id,
            procedure_asset_choice_inputs::variable_namespace_id,
            procedure_asset_choice_inputs::variable_id,
        ) as ::diesel::expression_methods::EqAll<(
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
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choice_inputs,
        ::aps_procedure_template_decision_variables::procedure_asset_choices
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choice_inputs,
        ::aps_procedure_template_decision_variables::procedure_template_decision_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choice_inputs,
        ::aps_resources::resources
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
        flowing_binding_id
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
                run_namespace_id,
                run_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::parent_procedure_namespace_id,
                ::aps_procedures::procedures::parent_procedure_id,
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id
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
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::archived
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
            + ::diesel_builders::SetColumn<procedure_asset_choices::flowing_binding_id>,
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
            + ::diesel_builders::TrySetColumn<procedure_asset_choices::flowing_binding_id>,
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
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureAssetChoiceKey>
        for (
            procedure_asset_choices::run_namespace_id,
            procedure_asset_choices::run_id,
            procedure_asset_choices::flowing_binding_namespace_id,
            procedure_asset_choices::flowing_binding_id,
        )
    {
        type Output = <(
            procedure_asset_choices::run_namespace_id,
            procedure_asset_choices::run_id,
            procedure_asset_choices::flowing_binding_namespace_id,
            procedure_asset_choices::flowing_binding_id,
        ) as ::diesel::expression_methods::EqAll<(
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
        ::aps_procedures::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choices,
        ::aps_resources::resources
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
                ::aps_procedure_template_decision_variables::procedure_asset_outcomes::parent_procedure_namespace_id,
                ::aps_procedure_template_decision_variables::procedure_asset_outcomes::parent_procedure_id,
                ::aps_procedure_template_decision_variables::procedure_asset_outcomes::step_namespace_id,
                ::aps_procedure_template_decision_variables::procedure_asset_outcomes::step_id,
                ::aps_procedure_template_decision_variables::procedure_asset_outcomes::flowing_binding_namespace_id,
                ::aps_procedure_template_decision_variables::procedure_asset_outcomes::flowing_binding_id,
                ::aps_procedure_template_decision_variables::procedure_asset_outcomes::iteration,
                ::aps_procedure_template_decision_variables::procedure_asset_outcomes::organization_namespace_id,
                ::aps_procedure_template_decision_variables::procedure_asset_outcomes::organization_id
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
                ::aps_procedure_template_decision_variables::procedure_template_decision_variables::namespace_id,
                ::aps_procedure_template_decision_variables::procedure_template_decision_variables::id,
                ::aps_procedure_template_decision_variables::procedure_template_decision_variables::step_namespace_id,
                ::aps_procedure_template_decision_variables::procedure_template_decision_variables::step_id,
                ::aps_procedure_template_decision_variables::procedure_template_decision_variables::value_kind_id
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
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::archived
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
                variable_namespace_id: self.variable_namespace_id,
                variable_id: self.variable_id,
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
                    key.variable_namespace_id,
                    key.variable_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcome_inputs,
        ::aps_procedure_template_decision_variables::procedure_asset_outcomes
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcome_inputs,
        ::aps_procedure_template_decision_variables::procedure_template_decision_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcome_inputs,
        ::aps_resources::resources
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
    #[diesel(belongs_to(aps_organizations::User, foreign_key = decided_by_id))]
    #[diesel(primary_key(
        parent_procedure_namespace_id,
        parent_procedure_id,
        step_namespace_id,
        step_id,
        flowing_binding_namespace_id,
        flowing_binding_id,
        iteration
    ))]
    #[table_model(
        foreign_key(
            (outcome_id),
            (::aps_procedure_template_decision_variables::asset_outcome_kinds::id)
        )
    )]
    #[table_model(
        foreign_key(
            (proposed_outcome_id),
            (::aps_procedure_template_decision_variables::asset_outcome_kinds::id)
        )
    )]
    #[table_model(foreign_key((decided_by_id), (::aps_organizations::users::id)))]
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
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::parent_procedure_namespace_id,
                ::aps_procedures::procedures::parent_procedure_id,
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id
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
                ::aps_organizations::app_installations::organization_namespace_id,
                ::aps_organizations::app_installations::organization_id,
                ::aps_organizations::app_installations::namespace_id,
                ::aps_organizations::app_installations::id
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
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::archived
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
    ::diesel_builders::prelude::unique_index!(
        procedure_asset_outcomes::parent_procedure_namespace_id,
        procedure_asset_outcomes::parent_procedure_id,
        procedure_asset_outcomes::step_namespace_id,
        procedure_asset_outcomes::step_id,
        procedure_asset_outcomes::flowing_binding_namespace_id,
        procedure_asset_outcomes::flowing_binding_id,
        procedure_asset_outcomes::iteration,
        procedure_asset_outcomes::organization_namespace_id,
        procedure_asset_outcomes::organization_id
    );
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
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::iteration>,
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
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::iteration>,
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
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            i64,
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
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_organizations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_procedure_template_decision_variables::asset_outcome_kinds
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
        ::aps_procedures::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_organizations::users
    );
}
pub use procedure_asset_outcomes_model::*;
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
            aps_procedure_templates::ParameterValueKind,
            foreign_key = value_kind_id
        )
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (value_kind_id),
            (::aps_procedure_templates::parameter_value_kinds::id)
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
    #[table_model(
        foreign_key(
            (
                source_step_namespace_id,
                source_step_id,
                parent_template_namespace_id,
                parent_template_id,
                source_slot_namespace_id,
                source_slot_id
            ),
            (
                ::aps_procedure_templates::procedure_template_slot_bindings::step_namespace_id,
                ::aps_procedure_templates::procedure_template_slot_bindings::step_id,
                ::aps_procedure_templates::procedure_template_slot_bindings::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slot_bindings::parent_template_id,
                ::aps_procedure_templates::procedure_template_slot_bindings::child_slot_namespace_id,
                ::aps_procedure_templates::procedure_template_slot_bindings::child_slot_id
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
                parameter_namespace_id,
                parameter_id,
                source_template_namespace_id,
                source_template_id,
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
                parent_template_namespace_id,
                parent_template_id,
                archived
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::archived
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
        procedure_template_decision_variables::name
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
        /// source_slot_namespace_id, source_slot_id) REFERENCES
        /// procedure_template_slot_bindings (step_namespace_id, step_id,
        /// parent_template_namespace_id, parent_template_id,
        /// child_slot_namespace_id, child_slot_id)` references, or `None` while
        /// one of its columns is null.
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
    /// source_slot_namespace_id, source_slot_id` columns of a
    /// `procedure_template_decision_variables` row from one key on its builder.
    pub trait SetProcedureTemplateDecisionVariableProcedureTemplateSlotBindingKey: Sized {
        /// Sets `source_step_namespace_id`, `source_step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `source_slot_namespace_id`, `source_slot_id` from `key`.
        fn procedure_template_slot_binding_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ProcedureTemplateSlotBindingKey,
        ) -> &mut Self;
        /// Sets `source_step_namespace_id`, `source_step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `source_slot_namespace_id`, `source_slot_id` from `key`.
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
            > + ::diesel_builders::SetColumn<procedure_template_decision_variables::source_slot_id>,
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
            self
        }
    }
    /// Checks and sets the `source_step_namespace_id, source_step_id,
    /// parent_template_namespace_id, parent_template_id,
    /// source_slot_namespace_id, source_slot_id` columns of a
    /// `procedure_template_decision_variables` row from one key on its builder.
    pub trait TrySetProcedureTemplateDecisionVariableProcedureTemplateSlotBindingKey:
        Sized
    {
        /// Checks and sets `source_step_namespace_id`, `source_step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `source_slot_namespace_id`, `source_slot_id` from `key`.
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
        /// `source_slot_namespace_id`, `source_slot_id` from `key`.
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
            > + ::diesel_builders::TrySetColumn<procedure_template_decision_variables::source_slot_id>,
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
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables,
        ::aps_procedure_templates::parameter_value_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables,
        ::aps_procedure_templates::procedure_template_parameters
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables,
        ::aps_resources::resources
    );
}
pub use procedure_template_decision_variables_model::*;
