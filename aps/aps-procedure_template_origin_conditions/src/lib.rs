#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_template_origin_conditions;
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
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::namespace_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::procedure_template_namespace_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::procedure_template_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::required_template_namespace_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::required_template_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::required_template_organization_namespace_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::required_template_organization_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::organization_namespace_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::organization_id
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
                required_template_namespace_id,
                required_template_id,
                origin_variable_namespace_id,
                origin_variable_id
            ),
            (
                ::aps_value_kinds::value_declarations::owner_namespace_id,
                ::aps_value_kinds::value_declarations::owner_id,
                ::aps_value_kinds::value_declarations::namespace_id,
                ::aps_value_kinds::value_declarations::id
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
        pub fn origin_variable_key(&self) -> Option<::aps_value_kinds::ValueDeclarationKey> {
            Some(::aps_value_kinds::ValueDeclarationKey {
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
            key: ::aps_value_kinds::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `required_template_namespace_id`, `required_template_id`,
        /// `origin_variable_namespace_id`, `origin_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn origin_variable_key(mut self, key: ::aps_value_kinds::ValueDeclarationKey) -> Self {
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
            key: ::aps_value_kinds::ValueDeclarationKey,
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
        ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_value_kinds::value_declarations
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
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::namespace_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::procedure_template_namespace_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::procedure_template_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::catalog_function_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::organization_namespace_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions::organization_id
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
                ::aps_procedure_template_origin_conditions::procedure_template_origin_condition_arguments::condition_namespace_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_condition_arguments::condition_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_condition_arguments::procedure_template_namespace_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_condition_arguments::procedure_template_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_condition_arguments::position,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_condition_arguments::fixed,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_condition_arguments::organization_namespace_id,
                ::aps_procedure_template_origin_conditions::procedure_template_origin_condition_arguments::organization_id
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
        ::aps_procedure_template_origin_conditions::procedure_template_origin_condition_arguments
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_procedure_template_origin_conditions::procedure_template_origin_conditions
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
        belongs_to(aps_value_kinds::CatalogFunction, foreign_key = catalog_function_id)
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
        foreign_key((catalog_function_id), (::aps_value_kinds::catalog_functions::id))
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
        ::aps_value_kinds::catalog_functions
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
