#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_value_declarations;
pub mod catalog_function_uses_model {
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
    /// When a catalog function is evaluated.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = catalog_function_uses)]
    pub struct CatalogFunctionUse {
        /// Use name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<catalog_function_uses::id>
        for <catalog_function_uses::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::catalog_function_uses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_function_uses::id::NAME,
                    ),
                );
            }
            if id.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::catalog_function_uses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_function_uses::id::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use catalog_function_uses_model::*;
pub mod catalog_functions_model {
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
    /// Function that templates and models call, written with its rows by the
    /// migration that adds it.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(aps_value_declarations::ValueKind, foreign_key = result_kind_id)
    )]
    #[diesel(
        belongs_to(aps_value_declarations::CatalogFunctionUse, foreign_key = use_id)
    )]
    #[diesel(
        belongs_to(aps_value_declarations::UnitRule, foreign_key = result_unit_rule_id)
    )]
    #[table_model(
        foreign_key((result_kind_id), (::aps_value_declarations::value_kinds::id))
    )]
    #[table_model(
        foreign_key((use_id), (::aps_value_declarations::catalog_function_uses::id))
    )]
    #[table_model(
        foreign_key((result_unit_rule_id), (::aps_value_declarations::unit_rules::id))
    )]
    #[diesel(table_name = catalog_functions)]
    pub struct CatalogFunction {
        /// Function name, which is the name of its SQL function.
        id: String,
        /// Kind of the result.
        #[infallible]
        result_kind_id: String,
        /// When the function is evaluated.
        #[infallible]
        use_id: String,
        /// Name the app lists the function by.
        label: String,
        /// What the function holds or computes, as the app shows it.
        description: String,
        /// Unit rule of a number result.
        #[infallible]
        result_unit_rule_id: Option<String>,
        /// Position of the number parameter whose unit a result under the rule
        /// `parameter` takes.
        #[infallible]
        result_unit_position: Option<i32>,
        /// Namespace of `owner_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        owner_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier the function owns its parameter declarations under in
        /// `value_declarations`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        owner_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        catalog_functions::owner_namespace_id,
        catalog_functions::owner_id
    );
    ::diesel_builders::prelude::unique_index!(
        catalog_functions::id,
        catalog_functions::result_kind_id
    );
    ::diesel_builders::prelude::unique_index!(
        catalog_functions::id,
        catalog_functions::owner_namespace_id,
        catalog_functions::owner_id
    );
    impl ::diesel_builders::ValidateColumn<catalog_functions::id>
        for <catalog_functions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::catalog_functions::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::catalog_functions::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<catalog_functions::label>
        for <catalog_functions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(label: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if label.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::catalog_functions::label::NAME,
                ));
            }
            if label.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::catalog_functions::label::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<catalog_functions::description>
        for <catalog_functions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::catalog_functions::description::NAME,
                ));
            }
            if description.chars().count() > 4096usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::catalog_functions::description::NAME,
                    4096usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<catalog_functions::table>
        for <catalog_functions::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(result_kind_id),
                Some(result_unit_rule_id),
                Some(result_unit_position),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    catalog_functions::result_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    catalog_functions::result_unit_rule_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    catalog_functions::result_unit_position,
                >>::may_get_column_ref(self),
            )
                && (match (
                    match (
                        match (
                            Some(
                                (result_kind_id.as_str() == "number")
                                    && result_unit_rule_id.as_deref().is_some(),
                            ),
                            result_unit_rule_id
                                .as_deref()
                                .zip(Some("unit"))
                                .map(|(left, right)| left != right),
                        ) {
                            (Some(false), _) | (_, Some(false)) => Some(false),
                            (Some(_), Some(_)) => Some(!false),
                            _ => None,
                        },
                        result_unit_rule_id
                            .as_deref()
                            .zip(Some("parameter"))
                            .map(|(left, right)| left == right)
                            .zip(Some((*result_unit_position).is_some()))
                            .map(|(left, right)| left == right),
                    ) {
                        (Some(false), _) | (_, Some(false)) => Some(false),
                        (Some(_), Some(_)) => Some(!false),
                        _ => None,
                    },
                    Some(
                        ((result_kind_id.as_str() != "number")
                            && result_unit_rule_id.as_deref().is_none())
                            && (*result_unit_position).is_none(),
                    ),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::catalog_functions::result_kind_id::NAME,
                            crate::catalog_functions::result_unit_rule_id::NAME,
                            crate::catalog_functions::result_unit_position::NAME,
                        ],
                        "((result_kind_id = 'number'::TEXT) AND (result_unit_rule_id IS NOT NULL) AND (result_unit_rule_id <> 'unit'::TEXT) AND ((result_unit_rule_id = 'parameter'::TEXT) = (result_unit_position IS NOT NULL))) OR ((result_kind_id <> 'number'::TEXT) AND (result_unit_rule_id IS NULL) AND (result_unit_position IS NULL))",
                    ),
                );
            }
            Ok(())
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_functions,
        ::aps_value_declarations::catalog_function_uses
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_functions,
        ::aps_value_declarations::unit_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_functions,
        ::aps_value_declarations::value_kinds
    );
}
pub use catalog_functions_model::*;
pub mod declaration_choices_model {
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
    /// One choice a declaration of kind `choice` offers.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(resource_namespace_id, resource_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                resource_namespace_id,
                resource_id,
                declaration_namespace_id,
                declaration_id,
                declaration_value_kind_id,
                declaration_storage_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::value_kind_id,
                ::aps_value_declarations::value_declarations::storage_id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                resource_namespace_id,
                resource_id,
                declaration_namespace_id,
                declaration_id,
                organization_namespace_id,
                organization_id,
                archived
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id,
                ::aps_value_declarations::value_declarations::archived
            )
        )
    )]
    #[diesel(table_name = declaration_choices)]
    pub struct DeclarationChoice {
        /// Namespace of `resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the declaration.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the choice.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `declaration_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_namespace_id: ::rosetta_uuid::Uuid,
        /// Declaration offering the choice.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_id: ::rosetta_uuid::Uuid,
        /// Constant `choice`, the kind of `declaration_id`.
        #[table_model(generated)]
        declaration_value_kind_id: String,
        /// Constant `text`, the storage of `declaration_id`.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        declaration_storage_id: ::aps_public_value_storage::ValueStorage,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the declaration.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state copied from `declaration_id`.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Text of the choice.
        choice: String,
        /// Place of the choice among the choices of its declaration.
        #[infallible]
        position: i32,
        /// Whether the choice is proposed when none is given.
        #[table_model(database_default)]
        #[infallible]
        is_default: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        declaration_choices::resource_namespace_id,
        declaration_choices::resource_id,
        declaration_choices::declaration_namespace_id,
        declaration_choices::declaration_id,
        declaration_choices::choice,
        declaration_choices::organization_namespace_id,
        declaration_choices::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        declaration_choices::resource_namespace_id,
        declaration_choices::resource_id,
        declaration_choices::declaration_namespace_id,
        declaration_choices::declaration_id,
        declaration_choices::position,
        declaration_choices::organization_namespace_id,
        declaration_choices::organization_id
    );
    impl ::diesel_builders::ValidateColumn<declaration_choices::choice>
        for <declaration_choices::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(choice: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if choice.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::declaration_choices::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::declaration_choices::choice::NAME,
                ));
            }
            if choice.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::declaration_choices::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::declaration_choices::choice::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl DeclarationChoice {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DeclarationChoiceKey {
            DeclarationChoiceKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `declaration_choices`.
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
    pub struct DeclarationChoiceKey {
        /// The `resource_namespace_id` column of the key.
        pub resource_namespace_id: ::rosetta_uuid::Uuid,
        /// The `resource_id` column of the key.
        pub resource_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `declaration_choices` row from one key on its
    /// builder.
    pub trait SetDeclarationChoiceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DeclarationChoiceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DeclarationChoiceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDeclarationChoiceKey for T
    where
        T: ::diesel::associations::HasTable<Table = declaration_choices::table>
            + ::diesel_builders::SetColumn<declaration_choices::resource_namespace_id>
            + ::diesel_builders::SetColumn<declaration_choices::resource_id>
            + ::diesel_builders::SetColumn<declaration_choices::namespace_id>
            + ::diesel_builders::SetColumn<declaration_choices::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DeclarationChoiceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<declaration_choices::resource_namespace_id>::set_column(
                self,
                key.resource_namespace_id,
            );
            ::diesel_builders::SetColumn::<declaration_choices::resource_id>::set_column(
                self,
                key.resource_id,
            );
            ::diesel_builders::SetColumn::<declaration_choices::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<declaration_choices::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<DeclarationChoiceKey>
        for (
            declaration_choices::resource_namespace_id,
            declaration_choices::resource_id,
            declaration_choices::namespace_id,
            declaration_choices::id,
        )
    {
        type Output = <(
            declaration_choices::resource_namespace_id,
            declaration_choices::resource_id,
            declaration_choices::namespace_id,
            declaration_choices::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: DeclarationChoiceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.resource_namespace_id, key.resource_id, key.namespace_id, key.id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        declaration_choices,
        ::aps_value_declarations::value_declarations
    );
}
pub use declaration_choices_model::*;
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
                ::aps_value_declarations::procedure_template_derived_variables::resource_namespace_id,
                ::aps_value_declarations::procedure_template_derived_variables::resource_id,
                ::aps_value_declarations::procedure_template_derived_variables::variable_namespace_id,
                ::aps_value_declarations::procedure_template_derived_variables::variable_id,
                ::aps_value_declarations::procedure_template_derived_variables::organization_namespace_id,
                ::aps_value_declarations::procedure_template_derived_variables::organization_id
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
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id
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
        ::aps_value_declarations::procedure_template_derived_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_arguments,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_arguments,
        ::aps_value_declarations::value_declarations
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
            (catalog_function_id, result_kind_id),
            (
                ::aps_value_declarations::catalog_functions::id,
                ::aps_value_declarations::catalog_functions::result_kind_id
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
        ::aps_value_declarations::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_value_declarations::procedure_template_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_template_derived_variables_model::*;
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
            aps_value_declarations::ParameterValueKind,
            foreign_key = value_kind_id
        )
    )]
    #[diesel(
        belongs_to(aps_value_declarations::QuantityKind, foreign_key = quantity_kind_id)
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
            (value_kind_id),
            (::aps_value_declarations::parameter_value_kinds::id)
        )
    )]
    #[table_model(
        foreign_key((quantity_kind_id), (::aps_value_declarations::quantity_kinds::id))
    )]
    #[table_model(
        foreign_key(
            (range_enforcement_id),
            (::aps_value_declarations::range_enforcements::id)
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
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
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
            if ::sql_values::postgres::PgFloat8::from(*default_number)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::default_number::NAME],
                        "default_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*default_number)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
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
            if ::sql_values::postgres::PgFloat8::from(*minimum_number)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::minimum_number::NAME],
                        "minimum_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*minimum_number)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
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
            if ::sql_values::postgres::PgFloat8::from(*maximum_number)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::maximum_number::NAME],
                        "maximum_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*maximum_number)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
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
            if ::sql_values::postgres::PgFloat8::from(*tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_parameters::tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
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
            if let (Some(value_kind_id), Some(quantity_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::quantity_kind_id,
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
                        "(quantity_kind_id IS NOT NULL) = (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(minimum_number), Some(maximum_number), Some(range_enforcement_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::minimum_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::maximum_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::range_enforcement_id,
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
                        "(range_enforcement_id = 'guideline'::TEXT) OR (minimum_number IS NOT NULL) OR (maximum_number IS NOT NULL)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(tolerance_percentage)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::tolerance_percentage,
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
                        "(tolerance_percentage IS NULL) OR (value_kind_id = 'number'::TEXT)",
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
                        "(value_kind_id = 'number'::TEXT) OR ((minimum_number IS NULL) AND (maximum_number IS NULL))",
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
                maximum_number.as_ref().is_some_and(|maximum_number| {
                    ::sql_values::postgres::PgFloat8::from(*minimum_number)
                        > ::sql_values::postgres::PgFloat8::from(*maximum_number)
                })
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
                    minimum_number.as_ref().is_some_and(|minimum_number| {
                        ::sql_values::postgres::PgFloat8::from(*default_number)
                            < ::sql_values::postgres::PgFloat8::from(*minimum_number)
                    })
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
                    maximum_number.as_ref().is_some_and(|maximum_number| {
                        ::sql_values::postgres::PgFloat8::from(*default_number)
                            > ::sql_values::postgres::PgFloat8::from(*maximum_number)
                    })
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
            if let (Some(value_kind_id), Some(default_number)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_number,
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
                        "(default_number IS NULL) OR (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(default_text)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_text,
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
                        "(default_text IS NULL) OR (value_kind_id = 'text'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(default_boolean)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::default_boolean,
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
                        "(default_boolean IS NULL) OR (value_kind_id = 'boolean'::TEXT)",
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
            ProcedureTemplateParameterKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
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
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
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
            + ::diesel_builders::SetColumn<
                procedure_template_parameters::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_parameters::procedure_template_id>
            + ::diesel_builders::SetColumn<procedure_template_parameters::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_parameters::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateParameterKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_parameters::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_parameters::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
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
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateParameterKey>
        for (
            procedure_template_parameters::procedure_template_namespace_id,
            procedure_template_parameters::procedure_template_id,
            procedure_template_parameters::namespace_id,
            procedure_template_parameters::id,
        )
    {
        type Output = <(
            procedure_template_parameters::procedure_template_namespace_id,
            procedure_template_parameters::procedure_template_id,
            procedure_template_parameters::namespace_id,
            procedure_template_parameters::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateParameterKey) -> Self::Output {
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
        procedure_template_parameters,
        ::aps_value_declarations::parameter_value_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_value_declarations::quantity_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_value_declarations::range_enforcements
    );
}
pub use procedure_template_parameters_model::*;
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
    #[table_model(ancestors(aps_value_declarations::value_declarations))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(aps_value_declarations::VariableDirection, foreign_key = direction_id)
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
        foreign_key((direction_id), (::aps_value_declarations::variable_directions::id))
    )]
    #[table_model(default(
        aps_value_declarations::value_declarations::table_name_id,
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
        #[same_as(aps_value_declarations::value_declarations::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Namespace of `organization_id`.
        #[same_as(aps_value_declarations::value_declarations::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[same_as(aps_value_declarations::value_declarations::organization_id)]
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
    impl
        ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::owner_namespace_id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::procedure_template_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.procedure_template_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::owner_id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::procedure_template_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.procedure_template_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::namespace_id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::id>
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
                ::aps_value_declarations::value_declarations::owner_namespace_id,
            > + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::owner_id>
            + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::namespace_id>
            + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::id>,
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
                ::aps_value_declarations::value_declarations::owner_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::owner_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    impl From<ProcedureTemplateVariableKey> for ::aps_value_declarations::ValueDeclarationKey {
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
        ::aps_value_declarations::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_variables,
        ::aps_value_declarations::variable_directions
    );
}
pub use procedure_template_variables_model::*;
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
    ::diesel_builders::prelude::unique_index!(quantity_kinds::id, quantity_kinds::ucum_code);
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
            ::ucumber::Unit::validate_strict(ucum_code.as_str()).map_err(|error| {
                ::validation_errors::ValidationError::generic(
                    <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    vec![crate::quantity_kinds::ucum_code::NAME],
                    Box::new(error),
                )
            })?;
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
pub mod unit_rules_model {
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
    /// Form of the unit rule of a number parameter or a number result of a
    /// catalog function.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = unit_rules)]
    pub struct UnitRule {
        /// Rule name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<unit_rules::id>
        for <unit_rules::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::unit_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::unit_rules::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::unit_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::unit_rules::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use unit_rules_model::*;
pub mod value_declarations_model {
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
    /// What a value holds and the limits it keeps, declared by a model
    /// property, a template variable or a catalog function parameter.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_table_names::TableName, foreign_key = table_name_id))]
    #[diesel(
        belongs_to(
            aps_value_declarations::RangeEnforcement,
            foreign_key = range_enforcement_id
        )
    )]
    #[diesel(belongs_to(aps_slot_roles::SlotRole, foreign_key = role_id))]
    #[diesel(primary_key(owner_namespace_id, owner_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                owner_namespace_id,
                owner_id,
                typing_declaration_namespace_id,
                typing_declaration_id,
                typing_declaration_value_kind_id,
                typing_declaration_storage_id,
                organization_namespace_id,
                organization_id
            ),
            (
                value_declarations::owner_namespace_id,
                value_declarations::owner_id,
                value_declarations::namespace_id,
                value_declarations::id,
                value_declarations::value_kind_id,
                value_declarations::storage_id,
                value_declarations::organization_namespace_id,
                value_declarations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                owner_namespace_id,
                owner_id,
                placed_into_declaration_namespace_id,
                placed_into_declaration_id,
                placed_into_declaration_value_kind_id,
                placed_into_declaration_storage_id,
                organization_namespace_id,
                organization_id
            ),
            (
                value_declarations::owner_namespace_id,
                value_declarations::owner_id,
                value_declarations::namespace_id,
                value_declarations::id,
                value_declarations::value_kind_id,
                value_declarations::storage_id,
                value_declarations::organization_namespace_id,
                value_declarations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                owner_namespace_id,
                owner_id,
                retrieved_from_declaration_namespace_id,
                retrieved_from_declaration_id,
                retrieved_from_declaration_value_kind_id,
                retrieved_from_declaration_storage_id,
                organization_namespace_id,
                organization_id
            ),
            (
                value_declarations::owner_namespace_id,
                value_declarations::owner_id,
                value_declarations::namespace_id,
                value_declarations::id,
                value_declarations::value_kind_id,
                value_declarations::storage_id,
                value_declarations::organization_namespace_id,
                value_declarations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                owner_namespace_id,
                owner_id,
                owner_kind,
                archived
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::kind,
                ::aps_resources::resources::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (catalog_function_owner_namespace_id, catalog_function_owner_id),
            (
                ::aps_value_declarations::catalog_functions::owner_namespace_id,
                ::aps_value_declarations::catalog_functions::owner_id
            )
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_table_names::table_names::id)))]
    #[table_model(
        foreign_key(
            (value_kind_id, storage_id),
            (
                ::aps_value_declarations::value_kinds::id,
                ::aps_value_declarations::value_kinds::storage_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (quantity_kind_id, ucum_code),
            (
                ::aps_value_declarations::quantity_kinds::id,
                ::aps_value_declarations::quantity_kinds::ucum_code
            )
        )
    )]
    #[table_model(
        foreign_key(
            (range_enforcement_id),
            (::aps_value_declarations::range_enforcements::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_model_namespace_id,
                asset_model_id,
                asset_model_archived,
                asset_model_organization_namespace_id,
                asset_model_organization_id
            ),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id,
                ::aps_asset_models::asset_models::archived,
                ::aps_asset_models::asset_models::organization_namespace_id,
                ::aps_asset_models::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_model_namespace_id,
                asset_model_id,
                asset_model_organization_namespace_id,
                asset_model_organization_id
            ),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id,
                ::aps_asset_models::asset_models::organization_namespace_id,
                ::aps_asset_models::asset_models::organization_id
            )
        )
    )]
    #[table_model(foreign_key((role_id), (::aps_slot_roles::slot_roles::id)))]
    #[diesel(table_name = value_declarations)]
    pub struct ValueDeclaration {
        /// Namespace of `owner_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        owner_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource or catalog function owning the declaration, the template of
        /// a template variable, the model of a model property and the function
        /// of a catalog function parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        owner_id: ::rosetta_uuid::Uuid,
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the declaration, shared by its copies under each copy
        /// of its owner.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Resource kind of the owner, fixed to `'ownable'` even for a catalog
        /// function parameter, whose owner is a catalog function.
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        owner_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `organization_id`, `NULL` exactly where the declaration
        /// has no owner.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto organization owning the declaration, `NULL` for a catalog
        /// function parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: Option<::rosetta_uuid::Uuid>,
        /// Archive state copied from the owning resource, always false for a
        /// catalog function parameter.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Namespace of `catalog_function_owner_id`.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        catalog_function_owner_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Owner of a catalog function parameter, `NULL` for a resource owner.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        catalog_function_owner_id: Option<::rosetta_uuid::Uuid>,
        /// Table holding the row that declares this value.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Kind of the value.
        #[infallible]
        value_kind_id: String,
        /// Storage of `value_kind_id`.
        #[infallible]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        storage_id: ::aps_public_value_storage::ValueStorage,
        /// Archive state of the row named by `asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        asset_model_archived: bool,
        /// Whether the value may be absent.
        #[table_model(database_default)]
        #[infallible]
        nullable: bool,
        /// Kind of quantity a number measures.
        #[infallible]
        quantity_kind_id: Option<String>,
        /// UCUM code copied from the named quantity kind.
        #[infallible]
        ucum_code: Option<String>,
        /// UCUM code of the unit a number is held in.
        unit: Option<String>,
        #[table_model(generated)]
        unit_text: String,
        /// Least number admitted, `-Infinity` without a lower bound.
        minimum_float: Option<f64>,
        /// Greatest number admitted, `Infinity` without an upper bound.
        maximum_float: Option<f64>,
        /// Tolerance of a number, as a percentage of the value.
        tolerance_percentage: Option<f64>,
        /// Whether a number or an integer outside its bounds is refused or
        /// flagged.
        #[infallible]
        range_enforcement_id: Option<String>,
        /// Number proposed when none is given.
        #[infallible]
        default_float: Option<f64>,
        /// Least integer admitted.
        #[infallible]
        minimum_integer: Option<i64>,
        /// Greatest integer admitted.
        #[infallible]
        maximum_integer: Option<i64>,
        /// Integer proposed when none is given.
        #[infallible]
        default_integer: Option<i64>,
        /// Boolean proposed when none is given.
        #[infallible]
        default_boolean: Option<bool>,
        /// Greatest number of characters of a text.
        maximum_length: Option<i32>,
        /// Text proposed when none is given.
        default_text: Option<String>,
        /// Whether an instant is compared with the clock of the server.
        #[infallible]
        clock_checked: Option<bool>,
        /// Namespace of `asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Model an asset, a model or a collection of assets belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto organization owning the row named by `asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_organization_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `typing_declaration_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        typing_declaration_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Declaration of a model whose value is the model of this asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        typing_declaration_id: Option<::rosetta_uuid::Uuid>,
        /// Kind of `typing_declaration_id`, `asset_model` where it is named.
        #[table_model(generated)]
        typing_declaration_value_kind_id: Option<String>,
        /// Storage of `typing_declaration_id`, `asset_model` where it is named.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        typing_declaration_storage_id: Option<::aps_public_value_storage::ValueStorage>,
        /// Role an asset or a collection of assets plays in its step.
        #[infallible]
        role_id: Option<String>,
        /// Whether this declaration names an asset model.
        #[table_model(generated)]
        has_asset_model: bool,
        /// Whether this declaration names a role.
        #[table_model(generated)]
        has_role: bool,
        /// Whether an asset must be named.
        #[infallible]
        requires_asset: Option<bool>,
        /// Namespace of `placed_into_declaration_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_declaration_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Declaration of the asset this asset is placed into.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_declaration_id: Option<::rosetta_uuid::Uuid>,
        /// Kind of `placed_into_declaration_id`, `asset` where it is named.
        #[table_model(generated)]
        placed_into_declaration_value_kind_id: Option<String>,
        /// Storage of `placed_into_declaration_id`, `asset` where it is named.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        placed_into_declaration_storage_id: Option<::aps_public_value_storage::ValueStorage>,
        /// Namespace of `retrieved_from_declaration_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_declaration_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Declaration of the asset this asset is retrieved from.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_declaration_id: Option<::rosetta_uuid::Uuid>,
        /// Kind of `retrieved_from_declaration_id`, `asset` where it is named.
        #[table_model(generated)]
        retrieved_from_declaration_value_kind_id: Option<String>,
        /// Storage of `retrieved_from_declaration_id`, `asset` where it is
        /// named.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        retrieved_from_declaration_storage_id: Option<::aps_public_value_storage::ValueStorage>,
        /// Fewest assets a collection holds.
        #[infallible]
        minimum_count: Option<i32>,
        /// Most assets a collection holds.
        #[infallible]
        maximum_count: Option<i32>,
        /// Whether a collection with fewer assets than `minimum_count` fails
        /// its step.
        #[infallible]
        shortfall_fails: Option<bool>,
    }
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::archived
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::table_name_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::value_kind_id,
        value_declarations::storage_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::archived
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::value_kind_id,
        value_declarations::storage_id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::has_asset_model,
        value_declarations::has_role
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::asset_model_namespace_id,
        value_declarations::asset_model_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::value_kind_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::asset_model_namespace_id,
        value_declarations::asset_model_id,
        value_declarations::asset_model_organization_namespace_id,
        value_declarations::asset_model_organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::role_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::value_kind_id,
        value_declarations::unit_text
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::value_kind_id,
        value_declarations::unit_text
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::role_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::maximum_length
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::owner_namespace_id,
        value_declarations::owner_id,
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::clock_checked
    );
    impl ::diesel_builders::ValidateColumn<value_declarations::owner_kind>
        for <value_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            owner_kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *owner_kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::value_declarations::owner_kind::NAME],
                    "owner_kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<value_declarations::unit>
        for <value_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(unit: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if unit.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_declarations::unit::NAME,
                ));
            }
            if unit.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_declarations::unit::NAME,
                    63usize,
                ));
            }
            ::ucumber::Unit::validate_strict(unit.as_str()).map_err(|error| {
                ::validation_errors::ValidationError::generic(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    vec![crate::value_declarations::unit::NAME],
                    Box::new(error),
                )
            })?;
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<value_declarations::minimum_float>
        for <value_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(minimum_float: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*minimum_float)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::value_declarations::minimum_float::NAME],
                    "minimum_float < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<value_declarations::maximum_float>
        for <value_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(maximum_float: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*maximum_float)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::value_declarations::maximum_float::NAME],
                    "maximum_float > '-Infinity'::DOUBLE PRECISION",
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*maximum_float)
                > ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::value_declarations::maximum_float::NAME],
                    "maximum_float <= 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<value_declarations::tolerance_percentage>
        for <value_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_declarations::tolerance_percentage::NAME,
                    0f64,
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(::validation_errors::ValidationError::smaller_than_value(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_declarations::tolerance_percentage::NAME,
                    100f64,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<value_declarations::maximum_length>
        for <value_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(maximum_length: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if maximum_length < &1i32 {
                return Err(::validation_errors::ValidationError::greater_than_value(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_declarations::maximum_length::NAME,
                    1f64,
                ));
            }
            if maximum_length > &65536i32 {
                return Err(::validation_errors::ValidationError::smaller_than_value(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_declarations::maximum_length::NAME,
                    65536f64,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<value_declarations::default_text>
        for <value_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(default_text: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if default_text.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_declarations::default_text::NAME,
                ));
            }
            if default_text.chars().count() > 65536usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_declarations::default_text::NAME,
                    65536usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<value_declarations::table>
        for <value_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(organization_namespace_id), Some(organization_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::organization_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::organization_id,
                >>::may_get_column_ref(self),
            ) && (*organization_namespace_id).is_none() != (*organization_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::organization_namespace_id::NAME,
                            crate::value_declarations::organization_id::NAME,
                        ],
                        "(organization_namespace_id IS NULL) = (organization_id IS NULL)",
                    ),
                );
            }
            if let (Some(organization_id), Some(archived)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::organization_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::archived,
                >>::may_get_column_ref(self),
            ) && !((*organization_id).is_some() || !*archived)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::organization_id::NAME,
                            crate::value_declarations::archived::NAME,
                        ],
                        "(organization_id IS NOT NULL) OR (NOT archived)",
                    ),
                );
            }
            if let (Some(quantity_kind_id), Some(ucum_code)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::quantity_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::ucum_code,
                >>::may_get_column_ref(self),
            ) && quantity_kind_id.as_deref().is_none() != ucum_code.as_deref().is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::quantity_kind_id::NAME,
                            crate::value_declarations::ucum_code::NAME,
                        ],
                        "(quantity_kind_id IS NULL) = (ucum_code IS NULL)",
                    ),
                );
            }
            if let (Some(asset_model_namespace_id), Some(asset_model_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::asset_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::asset_model_id,
                >>::may_get_column_ref(self),
            ) && (*asset_model_namespace_id).is_none() != (*asset_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::asset_model_namespace_id::NAME,
                            crate::value_declarations::asset_model_id::NAME,
                        ],
                        "(asset_model_namespace_id IS NULL) = (asset_model_id IS NULL)",
                    ),
                );
            }
            if let (Some(asset_model_id), Some(asset_model_organization_namespace_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::asset_model_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::asset_model_organization_namespace_id,
                >>::may_get_column_ref(self),
            )
                && (*asset_model_organization_namespace_id).is_none()
                    != (*asset_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::asset_model_organization_namespace_id::NAME,
                            crate::value_declarations::asset_model_id::NAME,
                        ],
                        "(asset_model_organization_namespace_id IS NULL) = (asset_model_id IS NULL)",
                    ),
                );
            }
            if let (Some(asset_model_id), Some(asset_model_organization_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::asset_model_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::asset_model_organization_id,
                >>::may_get_column_ref(self),
            ) && (*asset_model_organization_id).is_none() != (*asset_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::asset_model_organization_id::NAME,
                            crate::value_declarations::asset_model_id::NAME,
                        ],
                        "(asset_model_organization_id IS NULL) = (asset_model_id IS NULL)",
                    ),
                );
            }
            if let (Some(typing_declaration_namespace_id), Some(typing_declaration_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::typing_declaration_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::typing_declaration_id,
                >>::may_get_column_ref(self),
            ) && (*typing_declaration_namespace_id).is_none()
                != (*typing_declaration_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::value_declarations::typing_declaration_namespace_id::NAME,
                        crate::value_declarations::typing_declaration_id::NAME,
                    ],
                    "(typing_declaration_namespace_id IS NULL) = (typing_declaration_id IS NULL)",
                ));
            }
            if let (Some(placed_into_declaration_namespace_id), Some(placed_into_declaration_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::placed_into_declaration_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::placed_into_declaration_id,
                >>::may_get_column_ref(self),
            ) && (*placed_into_declaration_namespace_id).is_none()
                != (*placed_into_declaration_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::value_declarations::placed_into_declaration_namespace_id::NAME,
                        crate::value_declarations::placed_into_declaration_id::NAME,
                    ],
                    "(placed_into_declaration_namespace_id IS NULL) = (placed_into_declaration_id IS NULL)",
                ));
            }
            if let (Some(organization_id), Some(placed_into_declaration_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::organization_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::placed_into_declaration_id,
                >>::may_get_column_ref(self),
            )
                && !((*placed_into_declaration_id).is_none()
                    || (*organization_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::placed_into_declaration_id::NAME,
                            crate::value_declarations::organization_id::NAME,
                        ],
                        "(placed_into_declaration_id IS NULL) OR (organization_id IS NOT NULL)",
                    ),
                );
            }
            if let (
                Some(retrieved_from_declaration_namespace_id),
                Some(retrieved_from_declaration_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::retrieved_from_declaration_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::retrieved_from_declaration_id,
                >>::may_get_column_ref(self),
            ) && (*retrieved_from_declaration_namespace_id).is_none()
                != (*retrieved_from_declaration_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::value_declarations::retrieved_from_declaration_namespace_id::NAME,
                        crate::value_declarations::retrieved_from_declaration_id::NAME,
                    ],
                    "(retrieved_from_declaration_namespace_id IS NULL) = (retrieved_from_declaration_id IS NULL)",
                ));
            }
            if let (Some(organization_id), Some(retrieved_from_declaration_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::organization_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::retrieved_from_declaration_id,
                >>::may_get_column_ref(self),
            )
                && !((*retrieved_from_declaration_id).is_none()
                    || (*organization_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::retrieved_from_declaration_id::NAME,
                            crate::value_declarations::organization_id::NAME,
                        ],
                        "(retrieved_from_declaration_id IS NULL) OR (organization_id IS NOT NULL)",
                    ),
                );
            }
            if let (
                Some(value_kind_id),
                Some(quantity_kind_id),
                Some(unit),
                Some(minimum_float),
                Some(maximum_float),
                Some(tolerance_percentage),
                Some(default_float),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::quantity_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::unit,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::minimum_float,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_float,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::tolerance_percentage,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_float,
                >>::may_get_column_ref(self),
            )
                && !((((value_kind_id.as_str() == "number")
                    && (*minimum_float).is_some()) && (*maximum_float).is_some())
                    || (((((((value_kind_id.as_str() != "number")
                        && (*minimum_float).is_none()) && (*maximum_float).is_none())
                        && quantity_kind_id.as_deref().is_none())
                        && unit.as_deref().is_none())
                        && (*tolerance_percentage).is_none())
                        && (*default_float).is_none()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::value_kind_id::NAME,
                            crate::value_declarations::minimum_float::NAME,
                            crate::value_declarations::maximum_float::NAME,
                            crate::value_declarations::quantity_kind_id::NAME,
                            crate::value_declarations::unit::NAME,
                            crate::value_declarations::tolerance_percentage::NAME,
                            crate::value_declarations::default_float::NAME,
                        ],
                        "((value_kind_id = 'number'::TEXT) AND (minimum_float IS NOT NULL) AND (maximum_float IS NOT NULL)) OR ((value_kind_id <> 'number'::TEXT) AND (minimum_float IS NULL) AND (maximum_float IS NULL) AND (quantity_kind_id IS NULL) AND (unit IS NULL) AND (tolerance_percentage IS NULL) AND (default_float IS NULL))",
                    ),
                );
            }
            if let (Some(minimum_float), Some(maximum_float)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::minimum_float,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_float,
                >>::may_get_column_ref(self),
            )
                && minimum_float
                    .as_ref()
                    .is_some_and(|minimum_float| {
                        maximum_float
                            .as_ref()
                            .is_some_and(|maximum_float| {
                                ::sql_values::postgres::PgFloat8::from(*minimum_float)
                                    > ::sql_values::postgres::PgFloat8::from(*maximum_float)
                            })
                    })
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::value_declarations::minimum_float::NAME,
                        crate::value_declarations::maximum_float::NAME,
                    ),
                );
            }
            if let (Some(minimum_float), Some(maximum_float), Some(default_float)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::minimum_float,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_float,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_float,
                >>::may_get_column_ref(self),
            ) {
                if (*default_float)
                    .zip(Some(f64::NEG_INFINITY))
                    .map(|(left, right)| {
                        ::sql_values::postgres::PgFloat8::from(left)
                            > ::sql_values::postgres::PgFloat8::from(right)
                    }) == Some(false)
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[crate::value_declarations::default_float::NAME],
                            "default_float > '-Infinity'::DOUBLE PRECISION",
                        ),
                    );
                }
                if (*default_float)
                    .zip(Some(f64::INFINITY))
                    .map(|(left, right)| {
                        ::sql_values::postgres::PgFloat8::from(left)
                            < ::sql_values::postgres::PgFloat8::from(right)
                    }) == Some(false)
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[crate::value_declarations::default_float::NAME],
                            "default_float < 'Infinity'::DOUBLE PRECISION",
                        ),
                    );
                }
                if default_float
                    .as_ref()
                    .is_some_and(|default_float| {
                        minimum_float
                            .as_ref()
                            .is_some_and(|minimum_float| {
                                ::sql_values::postgres::PgFloat8::from(*default_float)
                                    < ::sql_values::postgres::PgFloat8::from(*minimum_float)
                            })
                    })
                {
                    return Err(
                        ::validation_errors::ValidationError::greater_than(
                            <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::value_declarations::default_float::NAME,
                            crate::value_declarations::minimum_float::NAME,
                        ),
                    );
                }
                if default_float
                    .as_ref()
                    .is_some_and(|default_float| {
                        maximum_float
                            .as_ref()
                            .is_some_and(|maximum_float| {
                                ::sql_values::postgres::PgFloat8::from(*default_float)
                                    > ::sql_values::postgres::PgFloat8::from(*maximum_float)
                            })
                    })
                {
                    return Err(
                        ::validation_errors::ValidationError::smaller_than(
                            <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::value_declarations::default_float::NAME,
                            crate::value_declarations::maximum_float::NAME,
                        ),
                    );
                }
            }
            if let (
                Some(value_kind_id),
                Some(minimum_integer),
                Some(maximum_integer),
                Some(default_integer),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::minimum_integer,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_integer,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_integer,
                >>::may_get_column_ref(self),
            )
                && !((((value_kind_id.as_str() == "integer")
                    && (*minimum_integer).is_some()) && (*maximum_integer).is_some())
                    || ((((value_kind_id.as_str() != "integer")
                        && (*minimum_integer).is_none()) && (*maximum_integer).is_none())
                        && (*default_integer).is_none()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::value_kind_id::NAME,
                            crate::value_declarations::minimum_integer::NAME,
                            crate::value_declarations::maximum_integer::NAME,
                            crate::value_declarations::default_integer::NAME,
                        ],
                        "((value_kind_id = 'integer'::TEXT) AND (minimum_integer IS NOT NULL) AND (maximum_integer IS NOT NULL)) OR ((value_kind_id <> 'integer'::TEXT) AND (minimum_integer IS NULL) AND (maximum_integer IS NULL) AND (default_integer IS NULL))",
                    ),
                );
            }
            if let (Some(minimum_integer), Some(maximum_integer)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::minimum_integer,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_integer,
                >>::may_get_column_ref(self),
            )
                && minimum_integer
                    .as_ref()
                    .is_some_and(|minimum_integer| {
                        maximum_integer
                            .as_ref()
                            .is_some_and(|maximum_integer| {
                                minimum_integer > maximum_integer
                            })
                    })
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::value_declarations::minimum_integer::NAME,
                        crate::value_declarations::maximum_integer::NAME,
                    ),
                );
            }
            if let (
                Some(minimum_integer),
                Some(maximum_integer),
                Some(default_integer),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::minimum_integer,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_integer,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_integer,
                >>::may_get_column_ref(self),
            ) {
                if default_integer
                    .as_ref()
                    .is_some_and(|default_integer| {
                        minimum_integer
                            .as_ref()
                            .is_some_and(|minimum_integer| {
                                default_integer < minimum_integer
                            })
                    })
                {
                    return Err(
                        ::validation_errors::ValidationError::greater_than(
                            <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::value_declarations::default_integer::NAME,
                            crate::value_declarations::minimum_integer::NAME,
                        ),
                    );
                }
                if default_integer
                    .as_ref()
                    .is_some_and(|default_integer| {
                        maximum_integer
                            .as_ref()
                            .is_some_and(|maximum_integer| {
                                default_integer > maximum_integer
                            })
                    })
                {
                    return Err(
                        ::validation_errors::ValidationError::smaller_than(
                            <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::value_declarations::default_integer::NAME,
                            crate::value_declarations::maximum_integer::NAME,
                        ),
                    );
                }
            }
            if let (Some(value_kind_id), Some(default_boolean)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_boolean,
                >>::may_get_column_ref(self),
            ) && !((value_kind_id.as_str() == "boolean") || (*default_boolean).is_none())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::value_kind_id::NAME,
                            crate::value_declarations::default_boolean::NAME,
                        ],
                        "(value_kind_id = 'boolean'::TEXT) OR (default_boolean IS NULL)",
                    ),
                );
            }
            if let (
                Some(value_kind_id),
                Some(storage_id),
                Some(maximum_length),
                Some(default_text),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::storage_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_length,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_text,
                >>::may_get_column_ref(self),
            )
                && !(((((*storage_id == ::aps_public_value_storage::ValueStorage::Text)
                    && ((value_kind_id.as_str() != "choice")
                        && (value_kind_id.as_str() != "molecular_formula")))
                    && (*maximum_length).is_some())
                    && ((value_kind_id.as_str() != "json")
                        || default_text.as_deref().is_none()))
                    || ((((*storage_id != ::aps_public_value_storage::ValueStorage::Text)
                        || ((value_kind_id.as_str() == "choice")
                            || (value_kind_id.as_str() == "molecular_formula")))
                        && (*maximum_length).is_none())
                        && default_text.as_deref().is_none()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::storage_id::NAME,
                            crate::value_declarations::value_kind_id::NAME,
                            crate::value_declarations::maximum_length::NAME,
                            crate::value_declarations::default_text::NAME,
                        ],
                        "((storage_id = 'text'::value_storage) AND (value_kind_id <> ALL(ARRAY['choice'::TEXT, 'molecular_formula'::TEXT])) AND (maximum_length IS NOT NULL) AND ((value_kind_id <> 'json'::TEXT) OR (default_text IS NULL))) OR (((storage_id <> 'text'::value_storage) OR (value_kind_id = ANY(ARRAY['choice'::TEXT, 'molecular_formula'::TEXT]))) AND (maximum_length IS NULL) AND (default_text IS NULL))",
                    ),
                );
            }
            if let (Some(maximum_length), Some(default_text)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_length,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_text,
                >>::may_get_column_ref(self),
            )
                && default_text
                    .as_deref()
                    .map(|value| value.chars().count())
                    .zip(*maximum_length)
                    .map(|(left, right)| {
                        i128::try_from(left).unwrap_or(i128::MAX) <= i128::from(right)
                    }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::default_text::NAME,
                            crate::value_declarations::maximum_length::NAME,
                        ],
                        "length(default_text) <= maximum_length",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(clock_checked)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::clock_checked,
                >>::may_get_column_ref(self),
            ) && (value_kind_id.as_str() == "instant") != (*clock_checked).is_some()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::value_kind_id::NAME,
                            crate::value_declarations::clock_checked::NAME,
                        ],
                        "(value_kind_id = 'instant'::TEXT) = (clock_checked IS NOT NULL)",
                    ),
                );
            }
            if let (
                Some(table_name_id),
                Some(value_kind_id),
                Some(asset_model_id),
                Some(typing_declaration_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::table_name_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::asset_model_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::typing_declaration_id,
                >>::may_get_column_ref(self),
            )
                && !((((*table_name_id
                    == ::aps_public_table_kind::TableKind::CatalogFunctionParameters)
                    && (*asset_model_id).is_none())
                    && (*typing_declaration_id).is_none())
                    || ((*table_name_id
                        != ::aps_public_table_kind::TableKind::CatalogFunctionParameters)
                        && ((((value_kind_id.as_str() == "asset")
                            && ((*asset_model_id).is_none()
                                != (*typing_declaration_id).is_none()))
                            || ((((value_kind_id.as_str() == "asset_model")
                                || (value_kind_id.as_str() == "asset_collection"))
                                && (*asset_model_id).is_some())
                                && (*typing_declaration_id).is_none()))
                            || (((((value_kind_id.as_str() != "asset")
                                && (value_kind_id.as_str() != "asset_model"))
                                && (value_kind_id.as_str() != "asset_collection"))
                                && (*asset_model_id).is_none())
                                && (*typing_declaration_id).is_none()))))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::table_name_id::NAME,
                            crate::value_declarations::asset_model_id::NAME,
                            crate::value_declarations::typing_declaration_id::NAME,
                            crate::value_declarations::value_kind_id::NAME,
                        ],
                        "((table_name_id = 'catalog_function_parameters'::table_kind) AND (asset_model_id IS NULL) AND (typing_declaration_id IS NULL)) OR ((table_name_id <> 'catalog_function_parameters'::table_kind) AND (((value_kind_id = 'asset'::TEXT) AND ((asset_model_id IS NULL) <> (typing_declaration_id IS NULL))) OR ((value_kind_id = ANY(ARRAY['asset_model'::TEXT, 'asset_collection'::TEXT])) AND (asset_model_id IS NOT NULL) AND (typing_declaration_id IS NULL)) OR ((value_kind_id <> ALL(ARRAY['asset'::TEXT, 'asset_model'::TEXT, 'asset_collection'::TEXT])) AND (asset_model_id IS NULL) AND (typing_declaration_id IS NULL))))",
                    ),
                );
            }
            if let (
                Some(table_name_id),
                Some(value_kind_id),
                Some(role_id),
                Some(requires_asset),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::table_name_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::role_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::requires_asset,
                >>::may_get_column_ref(self),
            ) {
                if (((value_kind_id.as_str() == "asset")
                    || (value_kind_id.as_str() == "asset_collection"))
                    && (*table_name_id
                        != ::aps_public_table_kind::TableKind::CatalogFunctionParameters))
                    != role_id.as_deref().is_some()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::value_declarations::value_kind_id::NAME,
                                crate::value_declarations::table_name_id::NAME,
                                crate::value_declarations::role_id::NAME,
                            ],
                            "((value_kind_id = ANY(ARRAY['asset'::TEXT, 'asset_collection'::TEXT])) AND (table_name_id <> 'catalog_function_parameters'::table_kind)) = (role_id IS NOT NULL)",
                        ),
                    );
                }
                if ((value_kind_id.as_str() == "asset")
                    && (*table_name_id
                        != ::aps_public_table_kind::TableKind::CatalogFunctionParameters))
                    != (*requires_asset).is_some()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::value_declarations::value_kind_id::NAME,
                                crate::value_declarations::table_name_id::NAME,
                                crate::value_declarations::requires_asset::NAME,
                            ],
                            "((value_kind_id = 'asset'::TEXT) AND (table_name_id <> 'catalog_function_parameters'::table_kind)) = (requires_asset IS NOT NULL)",
                        ),
                    );
                }
            }
            if let (
                Some(value_kind_id),
                Some(minimum_count),
                Some(maximum_count),
                Some(shortfall_fails),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::minimum_count,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_count,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::shortfall_fails,
                >>::may_get_column_ref(self),
            )
                && (match (
                    match (
                        match (
                            Some(
                                (((value_kind_id.as_str() == "asset_collection")
                                    && (*minimum_count).is_some())
                                    && (*maximum_count).is_some())
                                    && (*shortfall_fails).is_some(),
                            ),
                            (*minimum_count)
                                .zip(Some(0i32))
                                .map(|(left, right)| left >= right),
                        ) {
                            (Some(false), _) | (_, Some(false)) => Some(false),
                            (Some(_), Some(_)) => Some(!false),
                            _ => None,
                        },
                        (*minimum_count)
                            .zip(*maximum_count)
                            .map(|(left, right)| left <= right),
                    ) {
                        (Some(false), _) | (_, Some(false)) => Some(false),
                        (Some(_), Some(_)) => Some(!false),
                        _ => None,
                    },
                    Some(
                        (((value_kind_id.as_str() != "asset_collection")
                            && (*minimum_count).is_none()) && (*maximum_count).is_none())
                            && (*shortfall_fails).is_none(),
                    ),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::value_kind_id::NAME,
                            crate::value_declarations::minimum_count::NAME,
                            crate::value_declarations::maximum_count::NAME,
                            crate::value_declarations::shortfall_fails::NAME,
                        ],
                        "((value_kind_id = 'asset_collection'::TEXT) AND (minimum_count IS NOT NULL) AND (maximum_count IS NOT NULL) AND (shortfall_fails IS NOT NULL) AND (minimum_count >= 0) AND (minimum_count <= maximum_count)) OR ((value_kind_id <> 'asset_collection'::TEXT) AND (minimum_count IS NULL) AND (maximum_count IS NULL) AND (shortfall_fails IS NULL))",
                    ),
                );
            }
            if let (
                Some(minimum_float),
                Some(maximum_float),
                Some(range_enforcement_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::minimum_float,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_float,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::range_enforcement_id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    match (
                        range_enforcement_id
                            .as_deref()
                            .zip(Some("strict"))
                            .map(|(left, right)| left != right),
                        (*minimum_float)
                            .zip(Some(f64::NEG_INFINITY))
                            .map(|(left, right)| {
                                ::sql_values::postgres::PgFloat8::from(left)
                                    > ::sql_values::postgres::PgFloat8::from(right)
                            }),
                    ) {
                        (Some(true), _) | (_, Some(true)) => Some(true),
                        (Some(_), Some(_)) => Some(!true),
                        _ => None,
                    },
                    (*maximum_float)
                        .zip(Some(f64::INFINITY))
                        .map(|(left, right)| {
                            ::sql_values::postgres::PgFloat8::from(left)
                                < ::sql_values::postgres::PgFloat8::from(right)
                        }),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::range_enforcement_id::NAME,
                            crate::value_declarations::minimum_float::NAME,
                            crate::value_declarations::maximum_float::NAME,
                        ],
                        "(range_enforcement_id <> 'strict'::TEXT) OR (minimum_float > '-Infinity'::DOUBLE PRECISION) OR (maximum_float < 'Infinity'::DOUBLE PRECISION)",
                    ),
                );
            }
            if let (Some(organization_id), Some(table_name_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::organization_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::table_name_id,
                >>::may_get_column_ref(self),
            )
                && (*table_name_id
                    == ::aps_public_table_kind::TableKind::CatalogFunctionParameters)
                    != (*organization_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::table_name_id::NAME,
                            crate::value_declarations::organization_id::NAME,
                        ],
                        "(table_name_id = 'catalog_function_parameters'::table_kind) = (organization_id IS NULL)",
                    ),
                );
            }
            if let (Some(ucum_code), Some(unit)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::ucum_code,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::unit,
                >>::may_get_column_ref(self),
            )
                && (if unit
                    .as_deref()
                    .map(|argument0| ::ucumber::Unit::validate_strict(argument0).is_ok())
                    == Some(true)
                {
                    unit.as_deref()
                        .zip(ucum_code.as_deref())
                        .map(|(argument0, argument1)| {
                            ::ucumber::Unit::validate_commensurable(argument0, argument1)
                                .is_ok()
                        })
                } else {
                    Some(true)
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::unit::NAME,
                            crate::value_declarations::ucum_code::NAME,
                        ],
                        "CASE WHEN ucum_is_strict(unit) THEN ucum_is_commensurable(unit, ucum_code) ELSE true END",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ValueDeclaration {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ValueDeclarationKey {
            ValueDeclarationKey {
                owner_namespace_id: self.owner_namespace_id,
                owner_id: self.owner_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `value_declarations`.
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
    pub struct ValueDeclarationKey {
        /// The `owner_namespace_id` column of the key.
        pub owner_namespace_id: ::rosetta_uuid::Uuid,
        /// The `owner_id` column of the key.
        pub owner_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `value_declarations` row from one key on its
    /// builder.
    pub trait SetValueDeclarationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ValueDeclarationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ValueDeclarationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetValueDeclarationKey for T
    where
        T: ::diesel::associations::HasTable<Table = value_declarations::table>
            + ::diesel_builders::SetColumn<value_declarations::owner_namespace_id>
            + ::diesel_builders::SetColumn<value_declarations::owner_id>
            + ::diesel_builders::SetColumn<value_declarations::namespace_id>
            + ::diesel_builders::SetColumn<value_declarations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ValueDeclarationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<value_declarations::owner_namespace_id>::set_column(
                self,
                key.owner_namespace_id,
            );
            ::diesel_builders::SetColumn::<value_declarations::owner_id>::set_column(
                self,
                key.owner_id,
            );
            ::diesel_builders::SetColumn::<value_declarations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<value_declarations::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ValueDeclarationKey>
        for (
            value_declarations::owner_namespace_id,
            value_declarations::owner_id,
            value_declarations::namespace_id,
            value_declarations::id,
        )
    {
        type Output = <(
            value_declarations::owner_namespace_id,
            value_declarations::owner_id,
            value_declarations::namespace_id,
            value_declarations::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ValueDeclarationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.owner_namespace_id, key.owner_id, key.namespace_id, key.id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_value_declarations::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_value_declarations::quantity_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_value_declarations::range_enforcements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(value_declarations, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_slot_roles::slot_roles
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_table_names::table_names
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_value_declarations::value_kinds
    );
}
pub use value_declarations_model::*;
pub mod value_kinds_model {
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
    /// Kind of a declared value, over the storage that holds its payload. A
    /// kind over an existing storage is a row.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = value_kinds)]
    pub struct ValueKind {
        /// Kind name.
        id: String,
        /// Storage of the payload.
        #[infallible]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        storage_id: ::aps_public_value_storage::ValueStorage,
    }
    ::diesel_builders::prelude::unique_index!(value_kinds::id, value_kinds::storage_id);
    impl ::diesel_builders::ValidateColumn<value_kinds::id>
        for <value_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::value_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_kinds::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::value_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_kinds::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use value_kinds_model::*;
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
