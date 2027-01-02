#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_template_steps;
pub mod procedure_template_statements_model {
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
    /// What a template does for the samples that fail a step, stated for one
    /// step or, without a step, for every step of the template.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_procedure_template_steps::StepCase, foreign_key = case_id))]
    #[diesel(
        belongs_to(
            aps_procedure_template_steps::StatementAction,
            foreign_key = action_id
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
                step_namespace_id,
                step_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_steps::procedure_template_steps::namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_id,
                ::aps_procedure_template_steps::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key((case_id), (::aps_procedure_template_steps::step_cases::id))
    )]
    #[table_model(
        foreign_key((action_id), (::aps_procedure_template_steps::statement_actions::id))
    )]
    #[table_model(
        foreign_key(
            (
                statement_step_namespace_id,
                statement_step_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_steps::procedure_template_steps::namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_id,
                ::aps_procedure_template_steps::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_statements)]
    pub struct ProcedureTemplateStatement {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the statement.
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
        /// Template stating the statement.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `step_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Step the statement covers, absent on the statement of the whole
        /// template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: Option<::rosetta_uuid::Uuid>,
        /// Case the statement answers.
        #[infallible]
        case_id: String,
        /// What the statement does.
        #[infallible]
        action_id: String,
        /// Instruction a person follows under the action `instruction`.
        #[table_model(database_default)]
        instruction: Option<String>,
        /// Namespace of `statement_step_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        statement_step_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Step taking the samples under the action `step`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        statement_step_id: Option<::rosetta_uuid::Uuid>,
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_statements::instruction>
        for <procedure_template_statements::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(instruction: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if instruction.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_statements::instruction::NAME,
                    ),
                );
            }
            if instruction.chars().count() > 65536usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_statements::instruction::NAME,
                        65536usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_statements::table>
        for <procedure_template_statements::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(step_namespace_id), Some(step_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::step_namespace_id,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::step_id,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                )
                && (*step_namespace_id).is_none() != (*step_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_statements::step_namespace_id::NAME,
                            crate::procedure_template_statements::step_id::NAME,
                        ],
                        "(step_namespace_id IS NULL) = (step_id IS NULL)",
                    ),
                );
            }
            if let (Some(action_id), Some(instruction), Some(statement_step_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::action_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::instruction,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::statement_step_id,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                )
            {
                if (action_id.as_str() == "instruction") != instruction.as_deref().is_some() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_statements::action_id::NAME,
                                crate::procedure_template_statements::instruction::NAME,
                            ],
                            "(action_id = 'instruction'::TEXT) = (instruction IS NOT NULL)",
                        ),
                    );
                }
                if (action_id.as_str() == "step") != (*statement_step_id).is_some() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_statements::action_id::NAME,
                                crate::procedure_template_statements::statement_step_id::NAME,
                            ],
                            "(action_id = 'step'::TEXT) = (statement_step_id IS NOT NULL)",
                        ),
                    );
                }
            }
            if let (Some(statement_step_namespace_id), Some(statement_step_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_statements::statement_step_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_statements::statement_step_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && (*statement_step_namespace_id).is_none() != (*statement_step_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_statements::statement_step_namespace_id::NAME,
                            crate::procedure_template_statements::statement_step_id::NAME,
                        ],
                        "(statement_step_namespace_id IS NULL) = (statement_step_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStatement {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStatementKey {
            ProcedureTemplateStatementKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_statements`.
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
    pub struct ProcedureTemplateStatementKey {
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_statements` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateStatementKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStatementKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStatementKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStatementKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_statements::table>
            + ::diesel_builders::SetColumn<
                procedure_template_statements::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_statements::procedure_template_id>
            + ::diesel_builders::SetColumn<procedure_template_statements::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_statements::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStatementKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_statements::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_statements::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<procedure_template_statements::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_statements::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStatementKey>
        for (
            procedure_template_statements::procedure_template_namespace_id,
            procedure_template_statements::procedure_template_id,
            procedure_template_statements::namespace_id,
            procedure_template_statements::id,
        )
    {
        type Output = <(
            procedure_template_statements::procedure_template_namespace_id,
            procedure_template_statements::procedure_template_id,
            procedure_template_statements::namespace_id,
            procedure_template_statements::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStatementKey) -> Self::Output {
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
        procedure_template_statements,
        ::aps_procedure_template_steps::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_procedure_template_steps::statement_actions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_procedure_template_steps::step_cases
    );
}
pub use procedure_template_statements_model::*;
pub mod procedure_template_step_edges_model {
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
    /// The successor step starts only after the predecessor completes. A
    /// predecessor sits at a strictly lower position, so the steps of a parent
    /// form a DAG without a recursive check.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        parent_template_namespace_id,
        parent_template_id,
        predecessor_step_namespace_id,
        predecessor_step_id,
        successor_step_namespace_id,
        successor_step_id
    ))]
    #[table_model(
        foreign_key(
            (
                predecessor_step_namespace_id,
                predecessor_step_id,
                parent_template_namespace_id,
                parent_template_id,
                predecessor_position,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_steps::procedure_template_steps::namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_id,
                ::aps_procedure_template_steps::procedure_template_steps::position,
                ::aps_procedure_template_steps::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                successor_step_namespace_id,
                successor_step_id,
                parent_template_namespace_id,
                parent_template_id,
                successor_position,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_steps::procedure_template_steps::namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_id,
                ::aps_procedure_template_steps::procedure_template_steps::position,
                ::aps_procedure_template_steps::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::organization_id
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
    #[diesel(table_name = procedure_template_step_edges)]
    pub struct ProcedureTemplateStepEdge {
        /// Namespace of `predecessor_step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        predecessor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step that completes first.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        predecessor_step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `successor_step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        successor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step that starts after the predecessor completed.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        successor_step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template both steps belong to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Position of the predecessor, kept equal by the cascade.
        #[infallible]
        predecessor_position: i32,
        /// Position of the successor, kept equal by the cascade.
        #[infallible]
        successor_position: i32,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_step_edges::table>
        for <procedure_template_step_edges::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(predecessor_position), Some(successor_position)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_edges::predecessor_position,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_edges::successor_position,
                >>::may_get_column_ref(self),
            ) && predecessor_position >= successor_position
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_smaller_than(
                        <crate::procedure_template_step_edges::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_step_edges::predecessor_position::NAME,
                        crate::procedure_template_step_edges::successor_position::NAME,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStepEdge {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepEdgeKey {
            ProcedureTemplateStepEdgeKey {
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                predecessor_step_namespace_id: self.predecessor_step_namespace_id,
                predecessor_step_id: self.predecessor_step_id,
                successor_step_namespace_id: self.successor_step_namespace_id,
                successor_step_id: self.successor_step_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_step_edges`.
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
    pub struct ProcedureTemplateStepEdgeKey {
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `predecessor_step_namespace_id` column of the key.
        pub predecessor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `predecessor_step_id` column of the key.
        pub predecessor_step_id: ::rosetta_uuid::Uuid,
        /// The `successor_step_namespace_id` column of the key.
        pub successor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `successor_step_id` column of the key.
        pub successor_step_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_step_edges` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateStepEdgeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepEdgeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepEdgeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepEdgeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_edges::table>
            + ::diesel_builders::SetColumn<
                procedure_template_step_edges::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_edges::parent_template_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_edges::predecessor_step_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_edges::predecessor_step_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::successor_step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::successor_step_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepEdgeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::predecessor_step_namespace_id,
            >::set_column(self, key.predecessor_step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::predecessor_step_id,
            >::set_column(self, key.predecessor_step_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::successor_step_namespace_id,
            >::set_column(self, key.successor_step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::successor_step_id,
            >::set_column(self, key.successor_step_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepEdgeKey>
        for (
            procedure_template_step_edges::parent_template_namespace_id,
            procedure_template_step_edges::parent_template_id,
            procedure_template_step_edges::predecessor_step_namespace_id,
            procedure_template_step_edges::predecessor_step_id,
            procedure_template_step_edges::successor_step_namespace_id,
            procedure_template_step_edges::successor_step_id,
        )
    {
        type Output = <(
            procedure_template_step_edges::parent_template_namespace_id,
            procedure_template_step_edges::parent_template_id,
            procedure_template_step_edges::predecessor_step_namespace_id,
            procedure_template_step_edges::predecessor_step_id,
            procedure_template_step_edges::successor_step_namespace_id,
            procedure_template_step_edges::successor_step_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepEdgeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.predecessor_step_namespace_id,
                    key.predecessor_step_id,
                    key.successor_step_namespace_id,
                    key.successor_step_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_edges,
        ::aps_procedure_template_steps::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_edges,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_step_edges_model::*;
pub mod procedure_template_step_time_limits_model {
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
    /// How long after an earlier step a sample may start a step. A passed limit
    /// proposes the failure of the sample and refuses nothing.
    #[diesel(primary_key(
        parent_template_namespace_id,
        parent_template_id,
        step_namespace_id,
        step_id,
        from_step_namespace_id,
        from_step_id
    ))]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                step_value_kind_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_steps::procedure_template_steps::namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_id,
                ::aps_procedure_template_steps::procedure_template_steps::for_each_variable_value_kind_id,
                ::aps_procedure_template_steps::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                from_step_namespace_id,
                from_step_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_steps::procedure_template_steps::namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_id,
                ::aps_procedure_template_steps::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::organization_id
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
                duration_variable_namespace_id,
                duration_variable_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_kinds::value_declarations::owner_namespace_id,
                ::aps_value_kinds::value_declarations::owner_id,
                ::aps_value_kinds::value_declarations::namespace_id,
                ::aps_value_kinds::value_declarations::id,
                ::aps_value_kinds::value_declarations::organization_namespace_id,
                ::aps_value_kinds::value_declarations::organization_id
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
    #[diesel(table_name = procedure_template_step_time_limits)]
    pub struct ProcedureTemplateStepTimeLimit {
        /// Namespace of `step_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step whose start is limited, one that iterates samples.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `from_step_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        from_step_namespace_id: ::rosetta_uuid::Uuid,
        /// Earlier step whose completed run starts the clock of a sample.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        from_step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template both steps and the duration belong to.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Value kind the limited step iterates, always a collection of assets.
        #[table_model(generated)]
        step_value_kind_id: String,
        /// Namespace of `duration_variable_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        duration_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable holding the duration, a number of the quantity kind
        /// `duration`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        duration_variable_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        archived: bool,
    }
    impl ProcedureTemplateStepTimeLimit {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepTimeLimitKey {
            ProcedureTemplateStepTimeLimitKey {
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                from_step_namespace_id: self.from_step_namespace_id,
                from_step_id: self.from_step_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_step_time_limits`.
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
    pub struct ProcedureTemplateStepTimeLimitKey {
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `from_step_namespace_id` column of the key.
        pub from_step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `from_step_id` column of the key.
        pub from_step_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_step_time_limits` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateStepTimeLimitKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepTimeLimitKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepTimeLimitKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepTimeLimitKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_time_limits::table>
            + ::diesel_builders::SetColumn<
                procedure_template_step_time_limits::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_time_limits::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_step_time_limits::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_time_limits::step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_time_limits::from_step_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_time_limits::from_step_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepTimeLimitKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_time_limits::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_time_limits::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_time_limits::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_time_limits::step_id,
            >::set_column(self, key.step_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_time_limits::from_step_namespace_id,
            >::set_column(self, key.from_step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_time_limits::from_step_id,
            >::set_column(self, key.from_step_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepTimeLimitKey>
        for (
            procedure_template_step_time_limits::parent_template_namespace_id,
            procedure_template_step_time_limits::parent_template_id,
            procedure_template_step_time_limits::step_namespace_id,
            procedure_template_step_time_limits::step_id,
            procedure_template_step_time_limits::from_step_namespace_id,
            procedure_template_step_time_limits::from_step_id,
        )
    {
        type Output = <(
            procedure_template_step_time_limits::parent_template_namespace_id,
            procedure_template_step_time_limits::parent_template_id,
            procedure_template_step_time_limits::step_namespace_id,
            procedure_template_step_time_limits::step_id,
            procedure_template_step_time_limits::from_step_namespace_id,
            procedure_template_step_time_limits::from_step_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepTimeLimitKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.step_namespace_id,
                    key.step_id,
                    key.from_step_namespace_id,
                    key.from_step_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_time_limits,
        ::aps_procedure_template_steps::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_time_limits,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_time_limits,
        ::aps_value_kinds::value_declarations
    );
}
pub use procedure_template_step_time_limits_model::*;
pub mod procedure_template_steps_model {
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
    /// A step runs a published child template inside a parent template, one of
    /// its alternatives. The same child may run in several steps of one parent,
    /// told apart by the step name. Steps with equal `position` may run in
    /// parallel. A step with a flow slot partitions the assets the parent binds
    /// there among its runs, and decides per asset whether a repeated step runs
    /// again.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(parent_template_namespace_id, parent_template_id, namespace_id, id))]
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
                for_each_variable_namespace_id,
                for_each_variable_id,
                for_each_variable_value_kind_id,
                for_each_variable_storage_id
            ),
            (
                ::aps_value_kinds::value_declarations::owner_namespace_id,
                ::aps_value_kinds::value_declarations::owner_id,
                ::aps_value_kinds::value_declarations::namespace_id,
                ::aps_value_kinds::value_declarations::id,
                ::aps_value_kinds::value_declarations::value_kind_id,
                ::aps_value_kinds::value_declarations::storage_id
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
    #[table_model(
        foreign_key(
            (
                flow_slot_namespace_id,
                flow_slot_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_slot_roles::procedure_template_slots::namespace_id,
                ::aps_slot_roles::procedure_template_slots::id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_namespace_id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_id,
                ::aps_slot_roles::procedure_template_slots::organization_namespace_id,
                ::aps_slot_roles::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                decision_rule_namespace_id,
                decision_rule_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_rules::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_rules::procedure_template_id,
                ::aps_procedure_templates::procedure_template_rules::namespace_id,
                ::aps_procedure_templates::procedure_template_rules::id,
                ::aps_procedure_templates::procedure_template_rules::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_rules::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                failure_rule_namespace_id,
                failure_rule_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_rules::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_rules::procedure_template_id,
                ::aps_procedure_templates::procedure_template_rules::namespace_id,
                ::aps_procedure_templates::procedure_template_rules::id,
                ::aps_procedure_templates::procedure_template_rules::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_rules::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_steps)]
    pub struct ProcedureTemplateStep {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the step.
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
        /// Name, unique within the parent template.
        name: String,
        /// What the step achieves within the parent.
        #[table_model(database_default)]
        description: Option<String>,
        /// Suggested order of the step. A predecessor sits at a strictly lower
        /// position.
        position: i32,
        /// An optional step may be left without a completed procedure.
        #[table_model(database_default)]
        #[infallible]
        optional: bool,
        /// Namespace of `flow_slot_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flow_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent slot whose assets flow through the step, each bound by one
        /// run of the step at a time, and up to the bound child slot's maximum
        /// per run.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flow_slot_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `for_each_variable_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Collection variable of the parent template whose assets run the
        /// step, one sample or one load per run.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_variable_id: Option<::rosetta_uuid::Uuid>,
        /// Kind of `for_each_variable_id`, `asset_collection` where it is
        /// named.
        #[table_model(generated)]
        for_each_variable_value_kind_id: Option<String>,
        /// Storage of `for_each_variable_id`, `asset_collection` where it is
        /// named.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        for_each_variable_storage_id: Option<::aps_public_value_storage::ValueStorage>,
        /// Whether every asset runs the step again until a decision says done.
        #[table_model(database_default)]
        #[infallible]
        repeated: bool,
        /// Namespace of `decision_rule_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_rule_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Rule true when an asset runs the step again. The device evaluates it
        /// and proposes the decision.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_rule_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `failure_rule_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        failure_rule_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Rule true when a sample ready at the step fails there. The device
        /// evaluates it and proposes the failure decision.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        failure_rule_id: Option<::rosetta_uuid::Uuid>,
        /// Whether the performer may decide otherwise than the rule proposes.
        #[table_model(database_default)]
        #[infallible]
        decision_overridable: bool,
        /// Whether a run starts only once every asset of the batch closed at
        /// the predecessor steps, instead of each asset as it arrives.
        #[table_model(database_default)]
        #[infallible]
        waits_for_batch: bool,
        /// Whether the parent completes only once the step closed.
        #[table_model(database_default)]
        #[infallible]
        blocking: bool,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::name,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::for_each_variable_value_kind_id,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::position,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_steps::name>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_steps::description>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_steps::position>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(position: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if position < &0i32 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::position::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_steps::table>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(flow_slot_namespace_id), Some(flow_slot_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::flow_slot_namespace_id,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::flow_slot_id,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                )
                && (*flow_slot_namespace_id).is_none() != (*flow_slot_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::flow_slot_namespace_id::NAME,
                            crate::procedure_template_steps::flow_slot_id::NAME,
                        ],
                        "(flow_slot_namespace_id IS NULL) = (flow_slot_id IS NULL)",
                    ),
                );
            }
            if let (Some(for_each_variable_namespace_id), Some(for_each_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::for_each_variable_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::for_each_variable_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && (*for_each_variable_namespace_id).is_none() != (*for_each_variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::for_each_variable_namespace_id::NAME,
                            crate::procedure_template_steps::for_each_variable_id::NAME,
                        ],
                        "(for_each_variable_namespace_id IS NULL) = (for_each_variable_id IS NULL)",
                    ),
                );
            }
            if let (Some(flow_slot_id), Some(for_each_variable_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::flow_slot_id,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::for_each_variable_id,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                )
                && !((*flow_slot_id).is_none() || (*for_each_variable_id).is_none())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::flow_slot_id::NAME,
                            crate::procedure_template_steps::for_each_variable_id::NAME,
                        ],
                        "(flow_slot_id IS NULL) OR (for_each_variable_id IS NULL)",
                    ),
                );
            }
            if let (Some(decision_rule_namespace_id), Some(decision_rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::decision_rule_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::decision_rule_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && (*decision_rule_namespace_id).is_none() != (*decision_rule_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::decision_rule_namespace_id::NAME,
                            crate::procedure_template_steps::decision_rule_id::NAME,
                        ],
                        "(decision_rule_namespace_id IS NULL) = (decision_rule_id IS NULL)",
                    ),
                );
            }
            if let (Some(repeated), Some(decision_rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::repeated,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::decision_rule_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            ) && !((*decision_rule_id).is_none() || *repeated)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::decision_rule_id::NAME,
                            crate::procedure_template_steps::repeated::NAME,
                        ],
                        "(decision_rule_id IS NULL) OR repeated",
                    ),
                );
            }
            if let (Some(failure_rule_namespace_id), Some(failure_rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::failure_rule_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::failure_rule_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && (*failure_rule_namespace_id).is_none() != (*failure_rule_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::failure_rule_namespace_id::NAME,
                            crate::procedure_template_steps::failure_rule_id::NAME,
                        ],
                        "(failure_rule_namespace_id IS NULL) = (failure_rule_id IS NULL)",
                    ),
                );
            }
            if let (Some(for_each_variable_id), Some(failure_rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::for_each_variable_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::failure_rule_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && !((*failure_rule_id).is_none() || (*for_each_variable_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::failure_rule_id::NAME,
                            crate::procedure_template_steps::for_each_variable_id::NAME,
                        ],
                        "(failure_rule_id IS NULL) OR (for_each_variable_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStep {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepKey {
            ProcedureTemplateStepKey {
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_steps`.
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
    pub struct ProcedureTemplateStepKey {
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_steps` row from one key on
    /// its builder.
    pub trait SetProcedureTemplateStepKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_steps::table>
            + ::diesel_builders::SetColumn<procedure_template_steps::parent_template_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_steps::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_steps::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_steps::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_steps::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_steps::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<procedure_template_steps::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_steps::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepKey>
        for (
            procedure_template_steps::parent_template_namespace_id,
            procedure_template_steps::parent_template_id,
            procedure_template_steps::namespace_id,
            procedure_template_steps::id,
        )
    {
        type Output = <(
            procedure_template_steps::parent_template_namespace_id,
            procedure_template_steps::parent_template_id,
            procedure_template_steps::namespace_id,
            procedure_template_steps::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepKey) -> Self::Output {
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
        procedure_template_steps,
        ::aps_procedure_templates::procedure_template_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_slot_roles::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_value_kinds::value_declarations
    );
}
pub use procedure_template_steps_model::*;
pub mod statement_actions_model {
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
    /// What a statement does when its case arises.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = statement_actions)]
    pub struct StatementAction {
        /// Action name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<statement_actions::id>
        for <statement_actions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::statement_actions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::statement_actions::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::statement_actions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::statement_actions::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use statement_actions_model::*;
pub mod step_cases_model {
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
    /// Case of a step that a statement of its template answers.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = step_cases)]
    pub struct StepCase {
        /// Case name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<step_cases::id>
        for <step_cases::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::step_cases::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::step_cases::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::step_cases::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::step_cases::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use step_cases_model::*;
