#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_decisions;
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
pub mod decision_kinds_model {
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
    /// Kind of a decision a run records at a step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = decision_kinds)]
    pub struct DecisionKind {
        /// Kind name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<decision_kinds::id>
        for <decision_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::decision_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::decision_kinds::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::decision_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::decision_kinds::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use decision_kinds_model::*;
pub mod procedure_branch_decisions_model {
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
    /// The alternative a branch decision takes.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                namespace_id,
                id,
                decision_kind_id,
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_decisions::procedure_decisions::namespace_id,
                ::aps_procedure_decisions::procedure_decisions::id,
                ::aps_procedure_decisions::procedure_decisions::decision_kind_id,
                ::aps_procedure_decisions::procedure_decisions::step_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::step_id,
                ::aps_procedure_decisions::procedure_decisions::parent_template_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::parent_template_id,
                ::aps_procedure_decisions::procedure_decisions::parent_procedure_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::parent_procedure_id,
                ::aps_procedure_decisions::procedure_decisions::organization_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::organization_id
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
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_id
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
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_branch_decisions)]
    pub struct ProcedureBranchDecision {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the decision this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `branch`, the kind of the decision.
        #[table_model(generated)]
        decision_kind_id: String,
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
        /// Parent run deciding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step of the decision.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the step.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `chosen_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative taken.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `proposed_template_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        proposed_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Alternative the rules of the step proposed, absent when they
        /// proposed none.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        proposed_template_id: Option<::rosetta_uuid::Uuid>,
    }
    impl ::diesel_builders::ValidateRecord<procedure_branch_decisions::table>
        for <procedure_branch_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(proposed_template_namespace_id), Some(proposed_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_branch_decisions::proposed_template_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_branch_decisions::proposed_template_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && (*proposed_template_namespace_id).is_none() != (*proposed_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_branch_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_branch_decisions::proposed_template_namespace_id::NAME,
                            crate::procedure_branch_decisions::proposed_template_id::NAME,
                        ],
                        "(proposed_template_namespace_id IS NULL) = (proposed_template_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureBranchDecision {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureBranchDecisionKey {
            ProcedureBranchDecisionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_branch_decisions`.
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
    pub struct ProcedureBranchDecisionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_branch_decisions` row from one key
    /// on its builder.
    pub trait SetProcedureBranchDecisionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureBranchDecisionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureBranchDecisionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureBranchDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_branch_decisions::table>
            + ::diesel_builders::SetColumn<procedure_branch_decisions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_branch_decisions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureBranchDecisionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_branch_decisions::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_branch_decisions::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureBranchDecisionKey>
        for (procedure_branch_decisions::namespace_id, procedure_branch_decisions::id)
    {
        type Output = <(
            procedure_branch_decisions::namespace_id,
            procedure_branch_decisions::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureBranchDecisionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_branch_decisions,
        ::aps_procedure_decisions::procedure_decisions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_branch_decisions,
        ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives
    );
}
pub use procedure_branch_decisions_model::*;
pub mod procedure_decision_evaluation_inputs_model {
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
    /// A name an evaluation read, in the three forms of a decision input.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                evaluation_namespace_id,
                evaluation_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_decisions::procedure_decision_evaluations::namespace_id,
                ::aps_procedure_decisions::procedure_decision_evaluations::id,
                ::aps_procedure_decisions::procedure_decision_evaluations::parent_procedure_namespace_id,
                ::aps_procedure_decisions::procedure_decision_evaluations::parent_procedure_id,
                ::aps_procedure_decisions::procedure_decision_evaluations::organization_namespace_id,
                ::aps_procedure_decisions::procedure_decision_evaluations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                value_resource_namespace_id,
                value_resource_id,
                value_namespace_id,
                value_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::namespace_id,
                ::aps_values::values::id,
                ::aps_values::values::organization_namespace_id,
                ::aps_values::values::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                unwritten_variable_template_namespace_id,
                unwritten_variable_template_id,
                unwritten_variable_namespace_id,
                unwritten_variable_id
            ),
            (
                ::aps_value_kinds::value_declarations::owner_namespace_id,
                ::aps_value_kinds::value_declarations::owner_id,
                ::aps_value_kinds::value_declarations::namespace_id,
                ::aps_value_kinds::value_declarations::id
            )
        )
    )]
    #[diesel(table_name = procedure_decision_evaluation_inputs)]
    pub struct ProcedureDecisionEvaluationInput {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the input.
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
        /// Parent run deciding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `evaluation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        evaluation_namespace_id: ::rosetta_uuid::Uuid,
        /// Evaluation reading the name.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        evaluation_id: ::rosetta_uuid::Uuid,
        /// Name the rule read.
        read_name: String,
        /// Namespace of `value_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Value read, at the version the evaluation saw.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `value_resource_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_resource_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Resource owning the value read.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_resource_id: Option<::rosetta_uuid::Uuid>,
        /// Instant the device read for `now`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        now_instant: Option<::rosetta_utc::TimestampUTC>,
        /// Namespace of `unwritten_variable_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable read before any value of it was written.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `unwritten_variable_template_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Template of the unwritten variable.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_template_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_decision_evaluation_inputs::evaluation_namespace_id,
        procedure_decision_evaluation_inputs::evaluation_id,
        procedure_decision_evaluation_inputs::read_name,
        procedure_decision_evaluation_inputs::parent_procedure_namespace_id,
        procedure_decision_evaluation_inputs::parent_procedure_id,
        procedure_decision_evaluation_inputs::organization_namespace_id,
        procedure_decision_evaluation_inputs::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_decision_evaluation_inputs::read_name>
        for <procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(read_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if read_name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_decision_evaluation_inputs::read_name::NAME,
                    ),
                );
            }
            if read_name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_decision_evaluation_inputs::read_name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_decision_evaluation_inputs::table>
        for <procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(value_namespace_id),
                Some(value_id),
                Some(value_resource_namespace_id),
                Some(value_resource_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::value_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::value_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::value_resource_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::value_resource_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) {
                if (*value_namespace_id).is_none() != (*value_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_evaluation_inputs::value_namespace_id::NAME,
                                crate::procedure_decision_evaluation_inputs::value_id::NAME,
                            ],
                            "(value_namespace_id IS NULL) = (value_id IS NULL)",
                        ),
                    );
                }
                if (*value_id).is_none() != (*value_resource_namespace_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_evaluation_inputs::value_id::NAME,
                                crate::procedure_decision_evaluation_inputs::value_resource_namespace_id::NAME,
                            ],
                            "(value_id IS NULL) = (value_resource_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*value_resource_namespace_id).is_none() != (*value_resource_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_evaluation_inputs::value_resource_namespace_id::NAME,
                                crate::procedure_decision_evaluation_inputs::value_resource_id::NAME,
                            ],
                            "(value_resource_namespace_id IS NULL) = (value_resource_id IS NULL)",
                        ),
                    );
                }
            }
            if let (
                Some(unwritten_variable_namespace_id),
                Some(unwritten_variable_id),
                Some(unwritten_variable_template_namespace_id),
                Some(unwritten_variable_template_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::unwritten_variable_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::unwritten_variable_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::unwritten_variable_template_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::unwritten_variable_template_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) {
                if (*unwritten_variable_namespace_id).is_none()
                    != (*unwritten_variable_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_evaluation_inputs::unwritten_variable_namespace_id::NAME,
                                crate::procedure_decision_evaluation_inputs::unwritten_variable_id::NAME,
                            ],
                            "(unwritten_variable_namespace_id IS NULL) = (unwritten_variable_id IS NULL)",
                        ),
                    );
                }
                if (*unwritten_variable_id).is_none()
                    != (*unwritten_variable_template_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_evaluation_inputs::unwritten_variable_id::NAME,
                                crate::procedure_decision_evaluation_inputs::unwritten_variable_template_namespace_id::NAME,
                            ],
                            "(unwritten_variable_id IS NULL) = (unwritten_variable_template_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*unwritten_variable_template_namespace_id).is_none()
                    != (*unwritten_variable_template_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_evaluation_inputs::unwritten_variable_template_namespace_id::NAME,
                                crate::procedure_decision_evaluation_inputs::unwritten_variable_template_id::NAME,
                            ],
                            "(unwritten_variable_template_namespace_id IS NULL) = (unwritten_variable_template_id IS NULL)",
                        ),
                    );
                }
            }
            if let (Some(value_id), Some(now_instant), Some(unwritten_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::value_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::now_instant,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluation_inputs::unwritten_variable_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && !(((*value_id).is_some()
                && (*now_instant).is_none()
                && (*unwritten_variable_id).is_none())
                || ((*value_id).is_none()
                    && (*now_instant).is_some()
                    && (*unwritten_variable_id).is_none())
                || ((*value_id).is_none()
                    && (*now_instant).is_none()
                    && (*unwritten_variable_id).is_some()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_decision_evaluation_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_decision_evaluation_inputs::value_id::NAME,
                            crate::procedure_decision_evaluation_inputs::now_instant::NAME,
                            crate::procedure_decision_evaluation_inputs::unwritten_variable_id::NAME,
                        ],
                        "((value_id IS NOT NULL) AND (now_instant IS NULL) AND (unwritten_variable_id IS NULL)) OR ((value_id IS NULL) AND (now_instant IS NOT NULL) AND (unwritten_variable_id IS NULL)) OR ((value_id IS NULL) AND (now_instant IS NULL) AND (unwritten_variable_id IS NOT NULL))",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureDecisionEvaluationInput {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureDecisionEvaluationInputKey {
            ProcedureDecisionEvaluationInputKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `procedure_decision_evaluation_inputs
        /// (unwritten_variable_template_namespace_id,
        /// unwritten_variable_template_id, unwritten_variable_namespace_id,
        /// unwritten_variable_id) REFERENCES value_declarations
        /// (owner_namespace_id, owner_id, namespace_id, id)` references, or
        /// `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn unwritten_variable_key(&self) -> Option<::aps_value_kinds::ValueDeclarationKey> {
            Some(::aps_value_kinds::ValueDeclarationKey {
                owner_namespace_id: self.unwritten_variable_template_namespace_id?,
                owner_id: self.unwritten_variable_template_id?,
                namespace_id: self.unwritten_variable_namespace_id?,
                id: self.unwritten_variable_id?,
            })
        }
    }
    /// The primary key of a row of `procedure_decision_evaluation_inputs`.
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
    pub struct ProcedureDecisionEvaluationInputKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_decision_evaluation_inputs` row
    /// from one key on its builder.
    pub trait SetProcedureDecisionEvaluationInputKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureDecisionEvaluationInputKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureDecisionEvaluationInputKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionEvaluationInputKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_decision_evaluation_inputs::table>
            + ::diesel_builders::SetColumn<procedure_decision_evaluation_inputs::namespace_id>
            + ::diesel_builders::SetColumn<procedure_decision_evaluation_inputs::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureDecisionEvaluationInputKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluation_inputs::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_decision_evaluation_inputs::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureDecisionEvaluationInputKey>
        for (
            procedure_decision_evaluation_inputs::namespace_id,
            procedure_decision_evaluation_inputs::id,
        )
    {
        type Output =
            <(
                procedure_decision_evaluation_inputs::namespace_id,
                procedure_decision_evaluation_inputs::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureDecisionEvaluationInputKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `unwritten_variable_template_namespace_id,
    /// unwritten_variable_template_id, unwritten_variable_namespace_id,
    /// unwritten_variable_id` columns of a
    /// `procedure_decision_evaluation_inputs` row from one key on its builder.
    pub trait SetProcedureDecisionEvaluationInputUnwrittenVariableKey: Sized {
        /// Sets `unwritten_variable_template_namespace_id`,
        /// `unwritten_variable_template_id`, `unwritten_variable_namespace_id`,
        /// `unwritten_variable_id` from `key`.
        fn unwritten_variable_key_ref(
            &mut self,
            key: ::aps_value_kinds::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `unwritten_variable_template_namespace_id`,
        /// `unwritten_variable_template_id`, `unwritten_variable_namespace_id`,
        /// `unwritten_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn unwritten_variable_key(mut self, key: ::aps_value_kinds::ValueDeclarationKey) -> Self {
            self.unwritten_variable_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionEvaluationInputUnwrittenVariableKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_decision_evaluation_inputs::unwritten_variable_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_decision_evaluation_inputs::unwritten_variable_template_id,
            > + ::diesel_builders::SetColumn<
                procedure_decision_evaluation_inputs::unwritten_variable_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_decision_evaluation_inputs::unwritten_variable_id,
            >,
    {
        #[inline]
        fn unwritten_variable_key_ref(
            &mut self,
            key: ::aps_value_kinds::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluation_inputs::unwritten_variable_template_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluation_inputs::unwritten_variable_template_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluation_inputs::unwritten_variable_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluation_inputs::unwritten_variable_id,
            >::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluation_inputs,
        ::aps_procedure_decisions::procedure_decision_evaluations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluation_inputs,
        ::aps_value_kinds::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluation_inputs,
        ::aps_values::values
    );
}
pub use procedure_decision_evaluation_inputs_model::*;
pub mod procedure_decision_evaluations_model {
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
    /// A decision evaluated again on a corrected value, with the outcome
    /// confirmed.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(aps_procedure_decisions::AssetOutcomeKind, foreign_key = outcome_id)
    )]
    #[diesel(belongs_to(aps_users::User, foreign_key = confirmed_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                confirmed_by_installation_namespace_id,
                confirmed_by_installation_id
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
                decision_namespace_id,
                decision_id,
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_decisions::procedure_decisions::namespace_id,
                ::aps_procedure_decisions::procedure_decisions::id,
                ::aps_procedure_decisions::procedure_decisions::step_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::step_id,
                ::aps_procedure_decisions::procedure_decisions::parent_template_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::parent_template_id,
                ::aps_procedure_decisions::procedure_decisions::parent_procedure_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::parent_procedure_id,
                ::aps_procedure_decisions::procedure_decisions::organization_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::organization_id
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
                chosen_template_namespace_id,
                chosen_template_id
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
                value_resource_namespace_id,
                value_resource_id,
                value_namespace_id,
                value_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::namespace_id,
                ::aps_values::values::id,
                ::aps_values::values::organization_namespace_id,
                ::aps_values::values::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key((outcome_id), (::aps_procedure_decisions::asset_outcome_kinds::id))
    )]
    #[table_model(foreign_key((confirmed_by_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_decision_evaluations)]
    pub struct ProcedureDecisionEvaluation {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the evaluation.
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
        /// Parent run deciding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `decision_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_namespace_id: ::rosetta_uuid::Uuid,
        /// Decision evaluated again.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step of the decision.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the step.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `value_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_namespace_id: ::rosetta_uuid::Uuid,
        /// Corrected value the evaluation answers, at its version.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_id: ::rosetta_uuid::Uuid,
        /// Namespace of `value_resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the corrected value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_resource_id: ::rosetta_uuid::Uuid,
        /// Namespace of `chosen_template_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Alternative a branch decision takes on evaluation.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_id: Option<::rosetta_uuid::Uuid>,
        /// Outcome a loop decision takes on evaluation.
        #[table_model(database_default)]
        #[infallible]
        outcome_id: Option<String>,
        /// Whether a failure decision fails the sample on evaluation.
        #[table_model(database_default)]
        #[infallible]
        failed: Option<bool>,
        /// Why the outcome differs from the decision.
        #[table_model(database_default)]
        reason: Option<String>,
        /// connetto user who confirmed the outcome.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        confirmed_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `confirmed_by_installation_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        confirmed_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that confirmed the outcome.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        confirmed_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the outcome was confirmed, by the clock of the device that
        /// recorded it.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        confirmed_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_decision_evaluations::decision_namespace_id,
        procedure_decision_evaluations::decision_id,
        procedure_decision_evaluations::value_resource_namespace_id,
        procedure_decision_evaluations::value_resource_id,
        procedure_decision_evaluations::value_namespace_id,
        procedure_decision_evaluations::value_id,
        procedure_decision_evaluations::parent_procedure_namespace_id,
        procedure_decision_evaluations::parent_procedure_id,
        procedure_decision_evaluations::organization_namespace_id,
        procedure_decision_evaluations::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_decision_evaluations::namespace_id,
        procedure_decision_evaluations::id,
        procedure_decision_evaluations::parent_procedure_namespace_id,
        procedure_decision_evaluations::parent_procedure_id,
        procedure_decision_evaluations::organization_namespace_id,
        procedure_decision_evaluations::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_decision_evaluations::reason>
        for <procedure_decision_evaluations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_decision_evaluations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_decision_evaluations::reason::NAME,
                    ),
                );
            }
            if reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_decision_evaluations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_decision_evaluations::reason::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_decision_evaluations::confirmed_at>
        for <procedure_decision_evaluations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(confirmed_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *confirmed_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_decision_evaluations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_decision_evaluations::confirmed_at::NAME],
                        "confirmed_at <= (now() + '00:05:00'::INTERVAL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_decision_evaluations::table>
        for <procedure_decision_evaluations::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(chosen_template_namespace_id), Some(chosen_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluations::chosen_template_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluations::chosen_template_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && (*chosen_template_namespace_id).is_none() != (*chosen_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_decision_evaluations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_decision_evaluations::chosen_template_namespace_id::NAME,
                            crate::procedure_decision_evaluations::chosen_template_id::NAME,
                        ],
                        "(chosen_template_namespace_id IS NULL) = (chosen_template_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(confirmed_by_installation_namespace_id),
                Some(confirmed_by_installation_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluations::confirmed_by_installation_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluations::confirmed_by_installation_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && (*confirmed_by_installation_namespace_id).is_none()
                != (*confirmed_by_installation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_decision_evaluations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_decision_evaluations::confirmed_by_installation_namespace_id::NAME,
                            crate::procedure_decision_evaluations::confirmed_by_installation_id::NAME,
                        ],
                        "(confirmed_by_installation_namespace_id IS NULL) = (confirmed_by_installation_id IS NULL)",
                    ),
                );
            }
            if let (Some(confirmed_by_id), Some(confirmed_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluations::confirmed_by_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_evaluations::confirmed_by_installation_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && (*confirmed_by_id).is_some() == (*confirmed_by_installation_id).is_some()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_decision_evaluations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_decision_evaluations::confirmed_by_id::NAME,
                            crate::procedure_decision_evaluations::confirmed_by_installation_id::NAME,
                        ],
                        "(confirmed_by_id IS NOT NULL) <> (confirmed_by_installation_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureDecisionEvaluation {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureDecisionEvaluationKey {
            ProcedureDecisionEvaluationKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_template_step_alternatives` row
        /// that foreign key `procedure_decision_evaluations (step_namespace_id,
        /// step_id, parent_template_namespace_id, parent_template_id,
        /// chosen_template_namespace_id, chosen_template_id) REFERENCES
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
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                child_template_namespace_id: self.chosen_template_namespace_id?,
                child_template_id: self.chosen_template_id?,
            })
        }
    }
    /// The primary key of a row of `procedure_decision_evaluations`.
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
    pub struct ProcedureDecisionEvaluationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_decision_evaluations` row from one
    /// key on its builder.
    pub trait SetProcedureDecisionEvaluationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureDecisionEvaluationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureDecisionEvaluationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionEvaluationKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_decision_evaluations::table>
            + ::diesel_builders::SetColumn<procedure_decision_evaluations::namespace_id>
            + ::diesel_builders::SetColumn<procedure_decision_evaluations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureDecisionEvaluationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_decision_evaluations::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureDecisionEvaluationKey>
        for (procedure_decision_evaluations::namespace_id, procedure_decision_evaluations::id)
    {
        type Output = <(
            procedure_decision_evaluations::namespace_id,
            procedure_decision_evaluations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureDecisionEvaluationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `parent_template_namespace_id, parent_template_id,
    /// step_namespace_id, step_id, chosen_template_namespace_id,
    /// chosen_template_id` columns of a `procedure_decision_evaluations` row
    /// from one key on its builder.
    pub trait SetProcedureDecisionEvaluationProcedureTemplateStepAlternativeKey: Sized {
        /// Sets `parent_template_namespace_id`, `parent_template_id`,
        /// `step_namespace_id`, `step_id`, `chosen_template_namespace_id`,
        /// `chosen_template_id` from `key`.
        fn procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_procedure_template_step_alternatives::ProcedureTemplateStepAlternativeKey,
        ) -> &mut Self;
        /// Sets `parent_template_namespace_id`, `parent_template_id`,
        /// `step_namespace_id`, `step_id`, `chosen_template_namespace_id`,
        /// `chosen_template_id` from `key`.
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
    impl<T> SetProcedureDecisionEvaluationProcedureTemplateStepAlternativeKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_decision_evaluations::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_decision_evaluations::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_decision_evaluations::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_decision_evaluations::step_id>
            + ::diesel_builders::SetColumn<
                procedure_decision_evaluations::chosen_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_decision_evaluations::chosen_template_id>,
    {
        #[inline]
        fn procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_procedure_template_step_alternatives::ProcedureTemplateStepAlternativeKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluations::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluations::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluations::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<procedure_decision_evaluations::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluations::chosen_template_namespace_id,
            >::set_column(self, key.child_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_decision_evaluations::chosen_template_id,
            >::set_column(self, key.child_template_id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_procedure_decisions::asset_outcome_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_procedure_decisions::procedure_decisions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_users::users
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_evaluations,
        ::aps_values::values
    );
}
pub use procedure_decision_evaluations_model::*;
pub mod procedure_decision_inputs_model {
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
    /// A name a decision read, with the stored value, the device instant of
    /// `now` or the variable it found unwritten.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                decision_namespace_id,
                decision_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_decisions::procedure_decisions::namespace_id,
                ::aps_procedure_decisions::procedure_decisions::id,
                ::aps_procedure_decisions::procedure_decisions::parent_procedure_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::parent_procedure_id,
                ::aps_procedure_decisions::procedure_decisions::organization_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                value_resource_namespace_id,
                value_resource_id,
                value_namespace_id,
                value_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::namespace_id,
                ::aps_values::values::id,
                ::aps_values::values::organization_namespace_id,
                ::aps_values::values::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                unwritten_variable_template_namespace_id,
                unwritten_variable_template_id,
                unwritten_variable_namespace_id,
                unwritten_variable_id
            ),
            (
                ::aps_value_kinds::value_declarations::owner_namespace_id,
                ::aps_value_kinds::value_declarations::owner_id,
                ::aps_value_kinds::value_declarations::namespace_id,
                ::aps_value_kinds::value_declarations::id
            )
        )
    )]
    #[diesel(table_name = procedure_decision_inputs)]
    pub struct ProcedureDecisionInput {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the input.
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
        /// Parent run deciding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `decision_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_namespace_id: ::rosetta_uuid::Uuid,
        /// Decision reading the name.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_id: ::rosetta_uuid::Uuid,
        /// Name the rule read.
        read_name: String,
        /// Namespace of `value_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Value read, at the version the decision saw.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `value_resource_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_resource_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Resource owning the value read.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_resource_id: Option<::rosetta_uuid::Uuid>,
        /// Instant the device read for `now`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        now_instant: Option<::rosetta_utc::TimestampUTC>,
        /// Namespace of `unwritten_variable_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable read before any value of it was written.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `unwritten_variable_template_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Template of the unwritten variable.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        unwritten_variable_template_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_decision_inputs::decision_namespace_id,
        procedure_decision_inputs::decision_id,
        procedure_decision_inputs::read_name,
        procedure_decision_inputs::parent_procedure_namespace_id,
        procedure_decision_inputs::parent_procedure_id,
        procedure_decision_inputs::organization_namespace_id,
        procedure_decision_inputs::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_decision_inputs::read_name>
        for <procedure_decision_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(read_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if read_name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_decision_inputs::read_name::NAME,
                    ),
                );
            }
            if read_name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_decision_inputs::read_name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_decision_inputs::table>
        for <procedure_decision_inputs::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(value_namespace_id),
                Some(value_id),
                Some(value_resource_namespace_id),
                Some(value_resource_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::value_namespace_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::value_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::value_resource_namespace_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::value_resource_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            ) {
                if (*value_namespace_id).is_none() != (*value_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_inputs::value_namespace_id::NAME,
                                crate::procedure_decision_inputs::value_id::NAME,
                            ],
                            "(value_namespace_id IS NULL) = (value_id IS NULL)",
                        ),
                    );
                }
                if (*value_id).is_none() != (*value_resource_namespace_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_inputs::value_id::NAME,
                                crate::procedure_decision_inputs::value_resource_namespace_id::NAME,
                            ],
                            "(value_id IS NULL) = (value_resource_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*value_resource_namespace_id).is_none()
                    != (*value_resource_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_inputs::value_resource_namespace_id::NAME,
                                crate::procedure_decision_inputs::value_resource_id::NAME,
                            ],
                            "(value_resource_namespace_id IS NULL) = (value_resource_id IS NULL)",
                        ),
                    );
                }
            }
            if let (
                Some(unwritten_variable_namespace_id),
                Some(unwritten_variable_id),
                Some(unwritten_variable_template_namespace_id),
                Some(unwritten_variable_template_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::unwritten_variable_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::unwritten_variable_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::unwritten_variable_template_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::unwritten_variable_template_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) {
                if (*unwritten_variable_namespace_id).is_none()
                    != (*unwritten_variable_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_inputs::unwritten_variable_namespace_id::NAME,
                                crate::procedure_decision_inputs::unwritten_variable_id::NAME,
                            ],
                            "(unwritten_variable_namespace_id IS NULL) = (unwritten_variable_id IS NULL)",
                        ),
                    );
                }
                if (*unwritten_variable_id).is_none()
                    != (*unwritten_variable_template_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_inputs::unwritten_variable_id::NAME,
                                crate::procedure_decision_inputs::unwritten_variable_template_namespace_id::NAME,
                            ],
                            "(unwritten_variable_id IS NULL) = (unwritten_variable_template_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*unwritten_variable_template_namespace_id).is_none()
                    != (*unwritten_variable_template_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_decision_inputs::unwritten_variable_template_namespace_id::NAME,
                                crate::procedure_decision_inputs::unwritten_variable_template_id::NAME,
                            ],
                            "(unwritten_variable_template_namespace_id IS NULL) = (unwritten_variable_template_id IS NULL)",
                        ),
                    );
                }
            }
            if let (Some(value_id), Some(now_instant), Some(unwritten_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::value_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::now_instant,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decision_inputs::unwritten_variable_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            )
                && !(((*value_id).is_some() && (*now_instant).is_none()
                    && (*unwritten_variable_id).is_none())
                    || ((*value_id).is_none() && (*now_instant).is_some()
                        && (*unwritten_variable_id).is_none())
                    || ((*value_id).is_none() && (*now_instant).is_none()
                        && (*unwritten_variable_id).is_some()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_decision_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_decision_inputs::value_id::NAME,
                            crate::procedure_decision_inputs::now_instant::NAME,
                            crate::procedure_decision_inputs::unwritten_variable_id::NAME,
                        ],
                        "((value_id IS NOT NULL) AND (now_instant IS NULL) AND (unwritten_variable_id IS NULL)) OR ((value_id IS NULL) AND (now_instant IS NOT NULL) AND (unwritten_variable_id IS NULL)) OR ((value_id IS NULL) AND (now_instant IS NULL) AND (unwritten_variable_id IS NOT NULL))",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureDecisionInput {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureDecisionInputKey {
            ProcedureDecisionInputKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `procedure_decision_inputs
        /// (unwritten_variable_template_namespace_id,
        /// unwritten_variable_template_id, unwritten_variable_namespace_id,
        /// unwritten_variable_id) REFERENCES value_declarations
        /// (owner_namespace_id, owner_id, namespace_id, id)` references, or
        /// `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn unwritten_variable_key(&self) -> Option<::aps_value_kinds::ValueDeclarationKey> {
            Some(::aps_value_kinds::ValueDeclarationKey {
                owner_namespace_id: self.unwritten_variable_template_namespace_id?,
                owner_id: self.unwritten_variable_template_id?,
                namespace_id: self.unwritten_variable_namespace_id?,
                id: self.unwritten_variable_id?,
            })
        }
    }
    /// The primary key of a row of `procedure_decision_inputs`.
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
    pub struct ProcedureDecisionInputKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_decision_inputs` row from one key
    /// on its builder.
    pub trait SetProcedureDecisionInputKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureDecisionInputKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureDecisionInputKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionInputKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_decision_inputs::table>
            + ::diesel_builders::SetColumn<procedure_decision_inputs::namespace_id>
            + ::diesel_builders::SetColumn<procedure_decision_inputs::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureDecisionInputKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_decision_inputs::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_decision_inputs::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureDecisionInputKey>
        for (procedure_decision_inputs::namespace_id, procedure_decision_inputs::id)
    {
        type Output = <(
            procedure_decision_inputs::namespace_id,
            procedure_decision_inputs::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureDecisionInputKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `unwritten_variable_template_namespace_id,
    /// unwritten_variable_template_id, unwritten_variable_namespace_id,
    /// unwritten_variable_id` columns of a `procedure_decision_inputs` row from
    /// one key on its builder.
    pub trait SetProcedureDecisionInputUnwrittenVariableKey: Sized {
        /// Sets `unwritten_variable_template_namespace_id`,
        /// `unwritten_variable_template_id`, `unwritten_variable_namespace_id`,
        /// `unwritten_variable_id` from `key`.
        fn unwritten_variable_key_ref(
            &mut self,
            key: ::aps_value_kinds::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `unwritten_variable_template_namespace_id`,
        /// `unwritten_variable_template_id`, `unwritten_variable_namespace_id`,
        /// `unwritten_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn unwritten_variable_key(mut self, key: ::aps_value_kinds::ValueDeclarationKey) -> Self {
            self.unwritten_variable_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionInputUnwrittenVariableKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_decision_inputs::unwritten_variable_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_decision_inputs::unwritten_variable_template_id>
            + ::diesel_builders::SetColumn<procedure_decision_inputs::unwritten_variable_namespace_id>
            + ::diesel_builders::SetColumn<procedure_decision_inputs::unwritten_variable_id>,
    {
        #[inline]
        fn unwritten_variable_key_ref(
            &mut self,
            key: ::aps_value_kinds::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_decision_inputs::unwritten_variable_template_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_decision_inputs::unwritten_variable_template_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                procedure_decision_inputs::unwritten_variable_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_decision_inputs::unwritten_variable_id,
            >::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_inputs,
        ::aps_procedure_decisions::procedure_decisions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_inputs,
        ::aps_value_kinds::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decision_inputs,
        ::aps_values::values
    );
}
pub use procedure_decision_inputs_model::*;
pub mod procedure_decisions_model {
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
    /// A decision of a parent run at a step, for a sample or for the step as a
    /// whole, at a pass and an attempt. Its table by kind holds the outcome.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(aps_procedure_decisions::DecisionKind, foreign_key = decision_kind_id)
    )]
    #[diesel(belongs_to(aps_users::User, foreign_key = decided_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                decided_by_installation_namespace_id,
                decided_by_installation_id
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
    #[table_model(
        foreign_key(
            (
                for_each_value_namespace_id,
                for_each_value_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                for_each_value_asset_namespace_id,
                for_each_value_asset_id,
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
    #[table_model(
        foreign_key(
            (for_each_asset_namespace_id, for_each_asset_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[table_model(
        foreign_key((decision_kind_id), (::aps_procedure_decisions::decision_kinds::id))
    )]
    #[table_model(foreign_key((decided_by_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_decisions)]
    pub struct ProcedureDecision {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the decision.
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
        /// Parent run deciding.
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
        /// Step of the template of the parent run the decision is taken at.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Pass of the step the decision is taken at.
        #[table_model(database_default)]
        #[infallible]
        iteration: i64,
        /// Namespace of `for_each_value_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Collection value of the parent run holding the sample, absent for a
        /// step without a collection.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `for_each_asset_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Sample the decision is taken for, absent for a decision of the step
        /// as a whole.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_asset_id: Option<::rosetta_uuid::Uuid>,
        /// `for_each_asset_namespace_id` where `for_each_value_id` is present.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// `for_each_asset_id` where `for_each_value_id` is present, the sample
        /// as an element of the collection.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_value_asset_id: Option<::rosetta_uuid::Uuid>,
        /// Kind of the decision, the table holding its outcome.
        #[infallible]
        decision_kind_id: String,
        /// Attempt of the decision, 1 except for a failure decided again.
        #[infallible]
        attempt: i32,
        /// Why the performer decided otherwise than the proposal, or decided
        /// without one.
        #[table_model(database_default)]
        override_reason: Option<String>,
        /// connetto user who decided.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `decided_by_installation_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that decided.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the decision was taken, by the clock of the device that
        /// recorded it.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        decided_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_decisions::parent_procedure_namespace_id,
        procedure_decisions::parent_procedure_id,
        procedure_decisions::step_namespace_id,
        procedure_decisions::step_id,
        procedure_decisions::iteration,
        procedure_decisions::for_each_asset_namespace_id,
        procedure_decisions::for_each_asset_id,
        procedure_decisions::decision_kind_id,
        procedure_decisions::attempt,
        procedure_decisions::organization_namespace_id,
        procedure_decisions::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_decisions::namespace_id,
        procedure_decisions::id,
        procedure_decisions::parent_procedure_namespace_id,
        procedure_decisions::parent_procedure_id,
        procedure_decisions::organization_namespace_id,
        procedure_decisions::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_decisions::namespace_id,
        procedure_decisions::id,
        procedure_decisions::decision_kind_id,
        procedure_decisions::parent_procedure_namespace_id,
        procedure_decisions::parent_procedure_id,
        procedure_decisions::organization_namespace_id,
        procedure_decisions::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_decisions::namespace_id,
        procedure_decisions::id,
        procedure_decisions::step_namespace_id,
        procedure_decisions::step_id,
        procedure_decisions::parent_template_namespace_id,
        procedure_decisions::parent_template_id,
        procedure_decisions::parent_procedure_namespace_id,
        procedure_decisions::parent_procedure_id,
        procedure_decisions::organization_namespace_id,
        procedure_decisions::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_decisions::namespace_id,
        procedure_decisions::id,
        procedure_decisions::decision_kind_id,
        procedure_decisions::step_namespace_id,
        procedure_decisions::step_id,
        procedure_decisions::parent_template_namespace_id,
        procedure_decisions::parent_template_id,
        procedure_decisions::parent_procedure_namespace_id,
        procedure_decisions::parent_procedure_id,
        procedure_decisions::organization_namespace_id,
        procedure_decisions::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_decisions::override_reason>
        for <procedure_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(override_reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if override_reason.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_decisions::override_reason::NAME,
                ));
            }
            if override_reason.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_decisions::override_reason::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_decisions::decided_at>
        for <procedure_decisions::table as ::diesel_builders::TableExt>::NewValues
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
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedure_decisions::decided_at::NAME],
                    "decided_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_decisions::table>
        for <procedure_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(for_each_value_namespace_id), Some(for_each_value_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_decisions::for_each_value_namespace_id,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_decisions::for_each_value_id,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                )
                && (*for_each_value_namespace_id).is_none() != (*for_each_value_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_decisions::for_each_value_namespace_id::NAME,
                        crate::procedure_decisions::for_each_value_id::NAME,
                    ],
                    "(for_each_value_namespace_id IS NULL) = (for_each_value_id IS NULL)",
                ));
            }
            if let (Some(for_each_asset_namespace_id), Some(for_each_asset_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_decisions::for_each_asset_namespace_id,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_decisions::for_each_asset_id,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                )
                && (*for_each_asset_namespace_id).is_none() != (*for_each_asset_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_decisions::for_each_asset_namespace_id::NAME,
                        crate::procedure_decisions::for_each_asset_id::NAME,
                    ],
                    "(for_each_asset_namespace_id IS NULL) = (for_each_asset_id IS NULL)",
                ));
            }
            if let (Some(decision_kind_id), Some(attempt)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decisions::decision_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decisions::attempt,
                >>::may_get_column_ref(self),
            )
                && !((*attempt == 1i32)
                    || ((decision_kind_id.as_str() == "failure") && (*attempt > 1i32)))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_decisions::attempt::NAME,
                            crate::procedure_decisions::decision_kind_id::NAME,
                        ],
                        "(attempt = 1) OR ((decision_kind_id = 'failure'::TEXT) AND (attempt > 1))",
                    ),
                );
            }
            if let (Some(decided_by_installation_namespace_id), Some(decided_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_decisions::decided_by_installation_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_decisions::decided_by_installation_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && (*decided_by_installation_namespace_id).is_none()
                != (*decided_by_installation_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_decisions::decided_by_installation_namespace_id::NAME,
                        crate::procedure_decisions::decided_by_installation_id::NAME,
                    ],
                    "(decided_by_installation_namespace_id IS NULL) = (decided_by_installation_id IS NULL)",
                ));
            }
            Ok(())
        }
    }
    impl ProcedureDecision {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureDecisionKey {
            ProcedureDecisionKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_template_steps` row that foreign
        /// key `procedure_decisions (step_namespace_id, step_id,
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
        /// Returns the key of the `assets` row that foreign key
        /// `procedure_decisions (for_each_asset_namespace_id,
        /// for_each_asset_id) REFERENCES assets (namespace_id, id)` references,
        /// or `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn for_each_asset_key(&self) -> Option<::aps_assets::AssetKey> {
            Some(::aps_assets::AssetKey {
                namespace_id: self.for_each_asset_namespace_id?,
                id: self.for_each_asset_id?,
            })
        }
    }
    /// The primary key of a row of `procedure_decisions`.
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
    pub struct ProcedureDecisionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_decisions` row from one key on its
    /// builder.
    pub trait SetProcedureDecisionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureDecisionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureDecisionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_decisions::table>
            + ::diesel_builders::SetColumn<procedure_decisions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_decisions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureDecisionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_decisions::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_decisions::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureDecisionKey>
        for (procedure_decisions::namespace_id, procedure_decisions::id)
    {
        type Output = <(
            procedure_decisions::namespace_id,
            procedure_decisions::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureDecisionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `parent_template_namespace_id, parent_template_id,
    /// step_namespace_id, step_id` columns of a `procedure_decisions` row from
    /// one key on its builder.
    pub trait SetProcedureDecisionStepKey: Sized {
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
    impl<T> SetProcedureDecisionStepKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_decisions::parent_template_namespace_id>
            + ::diesel_builders::SetColumn<procedure_decisions::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_decisions::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_decisions::step_id>,
    {
        #[inline]
        fn step_key_ref(
            &mut self,
            key: ::aps_procedure_template_steps::ProcedureTemplateStepKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_decisions::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<procedure_decisions::parent_template_id>::set_column(
                self,
                key.parent_template_id,
            );
            ::diesel_builders::SetColumn::<procedure_decisions::step_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_decisions::step_id>::set_column(self, key.id);
            self
        }
    }
    /// Sets the `for_each_asset_namespace_id, for_each_asset_id` columns of a
    /// `procedure_decisions` row from one key on its builder.
    pub trait SetProcedureDecisionForEachAssetKey: Sized {
        /// Sets `for_each_asset_namespace_id`, `for_each_asset_id` from `key`.
        fn for_each_asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `for_each_asset_namespace_id`, `for_each_asset_id` from `key`.
        #[inline]
        #[must_use]
        fn for_each_asset_key(mut self, key: ::aps_assets::AssetKey) -> Self {
            self.for_each_asset_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureDecisionForEachAssetKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_decisions::for_each_asset_namespace_id>
            + ::diesel_builders::SetColumn<procedure_decisions::for_each_asset_id>,
    {
        #[inline]
        fn for_each_asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_decisions::for_each_asset_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_decisions::for_each_asset_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_values::asset_collection_elements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_decisions, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_procedure_decisions::decision_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_procedure_template_steps::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_decisions,
        ::aps_procedure_statuses::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_decisions, ::aps_users::users);
}
pub use procedure_decisions_model::*;
pub mod procedure_failure_decisions_model {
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
    /// Whether a failure decision fails a sample at a step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                namespace_id,
                id,
                decision_kind_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_decisions::procedure_decisions::namespace_id,
                ::aps_procedure_decisions::procedure_decisions::id,
                ::aps_procedure_decisions::procedure_decisions::decision_kind_id,
                ::aps_procedure_decisions::procedure_decisions::parent_procedure_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::parent_procedure_id,
                ::aps_procedure_decisions::procedure_decisions::organization_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_failure_decisions)]
    pub struct ProcedureFailureDecision {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the decision this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `failure`, the kind of the decision.
        #[table_model(generated)]
        decision_kind_id: String,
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
        /// Parent run deciding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Whether the sample fails.
        #[infallible]
        failed: bool,
        /// What the failure rule or a passed time limit proposed, absent for a
        /// failure decided by hand.
        #[table_model(database_default)]
        #[infallible]
        proposed_failed: Option<bool>,
        /// Free-text note, the reason of a failure decided by hand.
        #[table_model(database_default)]
        note: Option<String>,
    }
    impl ::diesel_builders::ValidateColumn<procedure_failure_decisions::note>
        for <procedure_failure_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(note: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if note.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_failure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_failure_decisions::note::NAME,
                    ),
                );
            }
            if note.chars().count() > 65536usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_failure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_failure_decisions::note::NAME,
                        65536usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_failure_decisions::table>
        for <procedure_failure_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(failed), Some(proposed_failed), Some(note)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_failure_decisions::failed,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_failure_decisions::proposed_failed,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_failure_decisions::note,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            ) && !(!*failed || (*proposed_failed).is_some() || note.as_deref().is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_failure_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_failure_decisions::failed::NAME,
                            crate::procedure_failure_decisions::proposed_failed::NAME,
                            crate::procedure_failure_decisions::note::NAME,
                        ],
                        "(NOT failed) OR (proposed_failed IS NOT NULL) OR (note IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureFailureDecision {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureFailureDecisionKey {
            ProcedureFailureDecisionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_failure_decisions`.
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
    pub struct ProcedureFailureDecisionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_failure_decisions` row from one key
    /// on its builder.
    pub trait SetProcedureFailureDecisionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureFailureDecisionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureFailureDecisionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureFailureDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_failure_decisions::table>
            + ::diesel_builders::SetColumn<procedure_failure_decisions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_failure_decisions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureFailureDecisionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_failure_decisions::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_failure_decisions::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureFailureDecisionKey>
        for (procedure_failure_decisions::namespace_id, procedure_failure_decisions::id)
    {
        type Output = <(
            procedure_failure_decisions::namespace_id,
            procedure_failure_decisions::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureFailureDecisionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_failure_decisions,
        ::aps_procedure_decisions::procedure_decisions
    );
}
pub use procedure_failure_decisions_model::*;
pub mod procedure_loop_decisions_model {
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
    /// Whether a loop decision runs the step again for a sample, closes it or
    /// fails the sample.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                namespace_id,
                id,
                decision_kind_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_decisions::procedure_decisions::namespace_id,
                ::aps_procedure_decisions::procedure_decisions::id,
                ::aps_procedure_decisions::procedure_decisions::decision_kind_id,
                ::aps_procedure_decisions::procedure_decisions::parent_procedure_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::parent_procedure_id,
                ::aps_procedure_decisions::procedure_decisions::organization_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key((outcome_id), (::aps_procedure_decisions::asset_outcome_kinds::id))
    )]
    #[table_model(
        foreign_key(
            (proposed_outcome_id),
            (::aps_procedure_decisions::asset_outcome_kinds::id)
        )
    )]
    #[diesel(table_name = procedure_loop_decisions)]
    pub struct ProcedureLoopDecision {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the decision this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `loop`, the kind of the decision.
        #[table_model(generated)]
        decision_kind_id: String,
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
        /// Parent run deciding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// `again`, `done` or `failed`.
        #[infallible]
        outcome_id: String,
        /// Outcome the decision rule proposed, absent when it proposed none.
        #[table_model(database_default)]
        #[infallible]
        proposed_outcome_id: Option<String>,
        /// Free-text note, the reason of a failure.
        #[table_model(database_default)]
        note: Option<String>,
    }
    impl ::diesel_builders::ValidateColumn<procedure_loop_decisions::note>
        for <procedure_loop_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(note: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if note.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_loop_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_loop_decisions::note::NAME,
                    ),
                );
            }
            if note.chars().count() > 65536usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_loop_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_loop_decisions::note::NAME,
                        65536usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_loop_decisions::table>
        for <procedure_loop_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(outcome_id), Some(note)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_loop_decisions::outcome_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_loop_decisions::note,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            ) && !((outcome_id.as_str() != "failed") || note.as_deref().is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_loop_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_loop_decisions::outcome_id::NAME,
                            crate::procedure_loop_decisions::note::NAME,
                        ],
                        "(outcome_id <> 'failed'::TEXT) OR (note IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureLoopDecision {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureLoopDecisionKey {
            ProcedureLoopDecisionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_loop_decisions`.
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
    pub struct ProcedureLoopDecisionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_loop_decisions` row from one key on
    /// its builder.
    pub trait SetProcedureLoopDecisionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureLoopDecisionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureLoopDecisionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureLoopDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_loop_decisions::table>
            + ::diesel_builders::SetColumn<procedure_loop_decisions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_loop_decisions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureLoopDecisionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_loop_decisions::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_loop_decisions::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureLoopDecisionKey>
        for (procedure_loop_decisions::namespace_id, procedure_loop_decisions::id)
    {
        type Output = <(
            procedure_loop_decisions::namespace_id,
            procedure_loop_decisions::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureLoopDecisionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_loop_decisions,
        ::aps_procedure_decisions::asset_outcome_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_loop_decisions,
        ::aps_procedure_decisions::procedure_decisions
    );
}
pub use procedure_loop_decisions_model::*;
pub mod procedure_skip_decisions_model {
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
    /// A sample skipping a step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                namespace_id,
                id,
                decision_kind_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_decisions::procedure_decisions::namespace_id,
                ::aps_procedure_decisions::procedure_decisions::id,
                ::aps_procedure_decisions::procedure_decisions::decision_kind_id,
                ::aps_procedure_decisions::procedure_decisions::parent_procedure_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::parent_procedure_id,
                ::aps_procedure_decisions::procedure_decisions::organization_namespace_id,
                ::aps_procedure_decisions::procedure_decisions::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_skip_decisions)]
    pub struct ProcedureSkipDecision {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the decision this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `skip`, the kind of the decision.
        #[table_model(generated)]
        decision_kind_id: String,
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
        /// Parent run deciding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Free-text note, why the step is skipped.
        #[table_model(database_default)]
        note: Option<String>,
    }
    impl ::diesel_builders::ValidateColumn<procedure_skip_decisions::note>
        for <procedure_skip_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(note: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if note.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_skip_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_skip_decisions::note::NAME,
                    ),
                );
            }
            if note.chars().count() > 65536usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_skip_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_skip_decisions::note::NAME,
                        65536usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureSkipDecision {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureSkipDecisionKey {
            ProcedureSkipDecisionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_skip_decisions`.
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
    pub struct ProcedureSkipDecisionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_skip_decisions` row from one key on
    /// its builder.
    pub trait SetProcedureSkipDecisionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureSkipDecisionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureSkipDecisionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureSkipDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_skip_decisions::table>
            + ::diesel_builders::SetColumn<procedure_skip_decisions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_skip_decisions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureSkipDecisionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_skip_decisions::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_skip_decisions::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureSkipDecisionKey>
        for (procedure_skip_decisions::namespace_id, procedure_skip_decisions::id)
    {
        type Output = <(
            procedure_skip_decisions::namespace_id,
            procedure_skip_decisions::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureSkipDecisionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_skip_decisions,
        ::aps_procedure_decisions::procedure_decisions
    );
}
pub use procedure_skip_decisions_model::*;
