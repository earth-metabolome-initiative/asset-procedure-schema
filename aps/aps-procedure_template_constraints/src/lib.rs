#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_template_constraints;
pub mod catalog_function_parameters_model {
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
    /// A parameter of a catalog function, keyed in the reserved namespace of
    /// catalog parameters.
    #[table_model(ancestors(aps_quantity_kinds::value_declarations))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_quantity_kinds::UnitRule, foreign_key = unit_rule_id))]
    #[diesel(primary_key(owner_namespace_id, owner_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (catalog_function_id, owner_namespace_id, owner_id),
            (
                ::aps_quantity_kinds::catalog_functions::id,
                ::aps_quantity_kinds::catalog_functions::owner_namespace_id,
                ::aps_quantity_kinds::catalog_functions::owner_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (catalog_function_id, unit_position, unit_position_value_kind_id),
            (
                catalog_function_parameters::catalog_function_id,
                catalog_function_parameters::position,
                catalog_function_parameters::value_kind_id
            )
        )
    )]
    #[table_model(foreign_key((unit_rule_id), (::aps_quantity_kinds::unit_rules::id)))]
    #[table_model(default(
        aps_quantity_kinds::value_declarations::table_name_id,
        ::aps_public_table_kind::TableKind::CatalogFunctionParameters
    ))]
    #[diesel(table_name = catalog_function_parameters)]
    pub struct CatalogFunctionParameter {
        /// Namespace of `owner_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        owner_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of `catalog_function_id` as the owner of its parameter
        /// declarations.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        owner_id: ::rosetta_uuid::Uuid,
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the declaration this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `catalog_function_parameters`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Function taking the parameter.
        #[infallible]
        catalog_function_id: String,
        /// Place of the parameter among the parameters of its function.
        #[infallible]
        position: i32,
        /// Name of the parameter.
        name: String,
        /// Label shown for the parameter.
        label: String,
        /// What the parameter receives.
        description: String,
        /// Whether the argument names a property.
        #[table_model(database_default)]
        #[infallible]
        names_property: bool,
        /// Whether the function takes every value a `for each` produced.
        #[table_model(database_default)]
        #[infallible]
        over_for_each: bool,
        /// Kind of the declaration.
        #[same_as(aps_quantity_kinds::value_declarations::value_kind_id)]
        #[infallible]
        value_kind_id: String,
        /// Unit of the declaration, empty where it names none.
        #[same_as(aps_quantity_kinds::value_declarations::unit_text)]
        #[table_model(database_default)]
        #[infallible]
        unit_text: String,
        /// How the unit of a number argument is judged.
        #[infallible]
        unit_rule_id: Option<String>,
        /// Position of the number parameter whose unit this parameter follows,
        /// under the rule `parameter`.
        #[infallible]
        unit_position: Option<i32>,
        /// Constant `number` where `unit_position` is present.
        #[table_model(generated)]
        unit_position_value_kind_id: Option<String>,
        /// Whether a number argument must be on a ratio scale.
        #[infallible]
        ratio_scale: Option<bool>,
    }
    ::diesel_builders::prelude::unique_index!(
        catalog_function_parameters::catalog_function_id,
        catalog_function_parameters::position
    );
    ::diesel_builders::prelude::unique_index!(
        catalog_function_parameters::catalog_function_id,
        catalog_function_parameters::position,
        catalog_function_parameters::value_kind_id
    );
    ::diesel_builders::prelude::unique_index!(
        catalog_function_parameters::owner_namespace_id,
        catalog_function_parameters::owner_id,
        catalog_function_parameters::namespace_id,
        catalog_function_parameters::id,
        catalog_function_parameters::catalog_function_id,
        catalog_function_parameters::position
    );
    impl ::diesel_builders::ValidateColumn<catalog_function_parameters::name>
        for <catalog_function_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::catalog_function_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_function_parameters::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::catalog_function_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_function_parameters::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<catalog_function_parameters::label>
        for <catalog_function_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(label: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if label.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::catalog_function_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_function_parameters::label::NAME,
                    ),
                );
            }
            if label.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::catalog_function_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_function_parameters::label::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<catalog_function_parameters::description>
        for <catalog_function_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::catalog_function_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_function_parameters::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 4096usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::catalog_function_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_function_parameters::description::NAME,
                        4096usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<catalog_function_parameters::table>
        for <catalog_function_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(value_kind_id), Some(unit_text), Some(unit_rule_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        catalog_function_parameters::value_kind_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        catalog_function_parameters::unit_text,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        catalog_function_parameters::unit_rule_id,
                    >>::may_get_column_ref(self),
                )
                && (match (
                    match (
                        match (
                            Some(
                                (value_kind_id.as_str() == "number")
                                    && unit_rule_id.as_deref().is_some(),
                            ),
                            unit_rule_id
                                .as_deref()
                                .zip(Some("product"))
                                .map(|(left, right)| left != right),
                        ) {
                            (Some(false), _) | (_, Some(false)) => Some(false),
                            (Some(_), Some(_)) => Some(!false),
                            _ => None,
                        },
                        unit_rule_id
                            .as_deref()
                            .zip(Some("unit"))
                            .map(|(left, right)| left == right)
                            .zip(Some(unit_text.as_str() != ""))
                            .map(|(left, right)| left == right),
                    ) {
                        (Some(false), _) | (_, Some(false)) => Some(false),
                        (Some(_), Some(_)) => Some(!false),
                        _ => None,
                    },
                    Some((value_kind_id.as_str() != "number") && unit_rule_id.as_deref().is_none()),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::catalog_function_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::catalog_function_parameters::value_kind_id::NAME,
                            crate::catalog_function_parameters::unit_rule_id::NAME,
                            crate::catalog_function_parameters::unit_text::NAME,
                        ],
                        "((value_kind_id = 'number'::TEXT) AND (unit_rule_id IS NOT NULL) AND (unit_rule_id <> 'product'::TEXT) AND ((unit_rule_id = 'unit'::TEXT) = (unit_text <> ''::TEXT))) OR ((value_kind_id <> 'number'::TEXT) AND (unit_rule_id IS NULL))",
                    ),
                );
            }
            if let (Some(position), Some(unit_rule_id), Some(unit_position)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        catalog_function_parameters::position,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        catalog_function_parameters::unit_rule_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        catalog_function_parameters::unit_position,
                    >>::may_get_column_ref(self),
                )
            {
                if Some((*unit_position).is_some())
                    .zip(
                        match (
                            Some(unit_rule_id.as_deref().is_some()),
                            unit_rule_id
                                .as_deref()
                                .zip(Some("parameter"))
                                .map(|(left, right)| left == right),
                        ) {
                            (Some(false), _) | (_, Some(false)) => Some(false),
                            (Some(_), Some(_)) => Some(!false),
                            _ => None,
                        },
                    )
                    .map(|(left, right)| left == right)
                    == Some(false)
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::catalog_function_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::catalog_function_parameters::unit_position::NAME,
                                crate::catalog_function_parameters::unit_rule_id::NAME,
                            ],
                            "(unit_position IS NOT NULL) = ((unit_rule_id IS NOT NULL) AND (unit_rule_id = 'parameter'::TEXT))",
                        ),
                    );
                }
                if (match (
                    Some((*unit_position).is_none()),
                    (*unit_position).zip(Some(*position)).map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::catalog_function_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::catalog_function_parameters::unit_position::NAME,
                                crate::catalog_function_parameters::position::NAME,
                            ],
                            "(unit_position IS NULL) OR (unit_position <> \"position\")",
                        ),
                    );
                }
            }
            if let (Some(value_kind_id), Some(ratio_scale)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        catalog_function_parameters::value_kind_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        catalog_function_parameters::ratio_scale,
                    >>::may_get_column_ref(self),
                )
                && (value_kind_id.as_str() == "number") != (*ratio_scale).is_some()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::catalog_function_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::catalog_function_parameters::value_kind_id::NAME,
                            crate::catalog_function_parameters::ratio_scale::NAME,
                        ],
                        "(value_kind_id = 'number'::TEXT) = (ratio_scale IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_quantity_kinds::value_declarations::owner_namespace_id>
        for CatalogFunctionParameter
    {
        fn get_column_ref(
            &self,
        ) -> &<catalog_function_parameters::owner_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.owner_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_quantity_kinds::value_declarations::owner_id>
        for CatalogFunctionParameter
    {
        fn get_column_ref(
            &self,
        ) -> &<catalog_function_parameters::owner_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.owner_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_quantity_kinds::value_declarations::namespace_id>
        for CatalogFunctionParameter
    {
        fn get_column_ref(
            &self,
        ) -> &<catalog_function_parameters::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_quantity_kinds::value_declarations::id>
        for CatalogFunctionParameter
    {
        fn get_column_ref(
            &self,
        ) -> &<catalog_function_parameters::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl CatalogFunctionParameter {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CatalogFunctionParameterKey {
            CatalogFunctionParameterKey {
                owner_namespace_id: self.owner_namespace_id,
                owner_id: self.owner_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `catalog_function_parameters`.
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
    pub struct CatalogFunctionParameterKey {
        /// The `owner_namespace_id` column of the key.
        pub owner_namespace_id: ::rosetta_uuid::Uuid,
        /// The `owner_id` column of the key.
        pub owner_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `catalog_function_parameters` row from one key
    /// on its builder.
    pub trait SetCatalogFunctionParameterKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CatalogFunctionParameterKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: CatalogFunctionParameterKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetCatalogFunctionParameterKey for T
    where
        T: ::diesel::associations::HasTable<Table = catalog_function_parameters::table>
            + ::diesel_builders::SetColumn<catalog_function_parameters::owner_namespace_id>
            + ::diesel_builders::SetColumn<catalog_function_parameters::owner_id>
            + ::diesel_builders::SetColumn<catalog_function_parameters::namespace_id>
            + ::diesel_builders::SetColumn<catalog_function_parameters::id>
            + ::diesel_builders::SetColumn<
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
            > + ::diesel_builders::SetColumn<::aps_quantity_kinds::value_declarations::owner_id>
            + ::diesel_builders::SetColumn<::aps_quantity_kinds::value_declarations::namespace_id>
            + ::diesel_builders::SetColumn<::aps_quantity_kinds::value_declarations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CatalogFunctionParameterKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                catalog_function_parameters::owner_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<catalog_function_parameters::owner_id>::set_column(
                self,
                key.owner_id,
            );
            ::diesel_builders::SetColumn::<catalog_function_parameters::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<catalog_function_parameters::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_quantity_kinds::value_declarations::owner_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                ::aps_quantity_kinds::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_quantity_kinds::value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    impl From<CatalogFunctionParameterKey> for ::aps_quantity_kinds::ValueDeclarationKey {
        #[inline]
        fn from(key: CatalogFunctionParameterKey) -> Self {
            Self {
                owner_namespace_id: key.owner_namespace_id,
                owner_id: key.owner_id,
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CatalogFunctionParameterKey>
        for (
            catalog_function_parameters::owner_namespace_id,
            catalog_function_parameters::owner_id,
            catalog_function_parameters::namespace_id,
            catalog_function_parameters::id,
        )
    {
        type Output = <(
            catalog_function_parameters::owner_namespace_id,
            catalog_function_parameters::owner_id,
            catalog_function_parameters::namespace_id,
            catalog_function_parameters::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: CatalogFunctionParameterKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.owner_namespace_id, key.owner_id, key.namespace_id, key.id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_function_parameters,
        ::aps_quantity_kinds::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_function_parameters,
        ::aps_quantity_kinds::unit_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_function_parameters,
        ::aps_quantity_kinds::value_declarations
    );
}
pub use catalog_function_parameters_model::*;
pub mod procedure_template_constraint_argument_values_model {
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
    /// A fixed value a template constraint takes at a position, a value of the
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
                constraint_namespace_id,
                constraint_id,
                procedure_template_namespace_id,
                procedure_template_id,
                catalog_function_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_constraints::procedure_template_constraints::namespace_id,
                ::aps_procedure_template_constraints::procedure_template_constraints::id,
                ::aps_procedure_template_constraints::procedure_template_constraints::procedure_template_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_constraints::procedure_template_id,
                ::aps_procedure_template_constraints::procedure_template_constraints::catalog_function_id,
                ::aps_procedure_template_constraints::procedure_template_constraints::organization_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_constraints::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                constraint_namespace_id,
                constraint_id,
                procedure_template_namespace_id,
                procedure_template_id,
                position,
                fixed,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_constraints::procedure_template_constraint_arguments::constraint_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_constraint_arguments::constraint_id,
                ::aps_procedure_template_constraints::procedure_template_constraint_arguments::procedure_template_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_constraint_arguments::procedure_template_id,
                ::aps_procedure_template_constraints::procedure_template_constraint_arguments::position,
                ::aps_procedure_template_constraints::procedure_template_constraint_arguments::fixed,
                ::aps_procedure_template_constraints::procedure_template_constraint_arguments::organization_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_constraint_arguments::organization_id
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
        ::aps_public_table_kind::TableKind::ProcedureTemplateConstraintArgumentValues
    ))]
    #[diesel(table_name = procedure_template_constraint_argument_values)]
    pub struct ProcedureTemplateConstraintArgumentValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `procedure_template_constraint_argument_values`, the table
        /// of this row.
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
        /// connetto organization owning the template.
        #[same_as(aps_values::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the constraint, which owns the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `constraint_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        constraint_namespace_id: ::rosetta_uuid::Uuid,
        /// Constraint taking the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        constraint_id: ::rosetta_uuid::Uuid,
        /// Function of the constraint.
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
        procedure_template_constraint_argument_values::constraint_namespace_id,
        procedure_template_constraint_argument_values::constraint_id,
        procedure_template_constraint_argument_values::procedure_template_namespace_id,
        procedure_template_constraint_argument_values::procedure_template_id,
        procedure_template_constraint_argument_values::position,
        procedure_template_constraint_argument_values::organization_namespace_id,
        procedure_template_constraint_argument_values::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_values::values::resource_namespace_id>
        for ProcedureTemplateConstraintArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_constraint_argument_values::procedure_template_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.procedure_template_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::resource_id>
        for ProcedureTemplateConstraintArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_constraint_argument_values::procedure_template_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.procedure_template_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::namespace_id>
        for ProcedureTemplateConstraintArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_constraint_argument_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::id>
        for ProcedureTemplateConstraintArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_constraint_argument_values::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ProcedureTemplateConstraintArgumentValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateConstraintArgumentValueKey {
            ProcedureTemplateConstraintArgumentValueKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of
    /// `procedure_template_constraint_argument_values`.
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
    pub struct ProcedureTemplateConstraintArgumentValueKey {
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
    /// `procedure_template_constraint_argument_values` row from one key on its
    /// builder.
    pub trait SetProcedureTemplateConstraintArgumentValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateConstraintArgumentValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateConstraintArgumentValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateConstraintArgumentValueKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_template_constraint_argument_values::table,
            > + ::diesel_builders::SetColumn<
                procedure_template_constraint_argument_values::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_constraint_argument_values::procedure_template_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_constraint_argument_values::namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_constraint_argument_values::id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_id>
            + ::diesel_builders::SetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateConstraintArgumentValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_constraint_argument_values::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_constraint_argument_values::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_constraint_argument_values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_constraint_argument_values::id,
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
    impl From<ProcedureTemplateConstraintArgumentValueKey> for ::aps_values::ValueKey {
        #[inline]
        fn from(key: ProcedureTemplateConstraintArgumentValueKey) -> Self {
            Self {
                resource_namespace_id: key.procedure_template_namespace_id,
                resource_id: key.procedure_template_id,
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateConstraintArgumentValueKey>
        for (
            procedure_template_constraint_argument_values::procedure_template_namespace_id,
            procedure_template_constraint_argument_values::procedure_template_id,
            procedure_template_constraint_argument_values::namespace_id,
            procedure_template_constraint_argument_values::id,
        )
    {
        type Output = <(
            procedure_template_constraint_argument_values::procedure_template_namespace_id,
            procedure_template_constraint_argument_values::procedure_template_id,
            procedure_template_constraint_argument_values::namespace_id,
            procedure_template_constraint_argument_values::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateConstraintArgumentValueKey) -> Self::Output {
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
        procedure_template_constraint_argument_values,
        ::aps_procedure_template_constraints::catalog_function_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_argument_values,
        ::aps_procedure_template_constraints::procedure_template_constraint_arguments
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_argument_values,
        ::aps_procedure_template_constraints::procedure_template_constraints
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_argument_values,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_argument_values,
        ::aps_values::values
    );
}
pub use procedure_template_constraint_argument_values_model::*;
pub mod procedure_template_constraint_arguments_model {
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
    /// An argument of a template constraint at a position, a variable of the
    /// template or a fixed value that
    /// `procedure_template_constraint_argument_values` holds.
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
                constraint_namespace_id,
                constraint_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_constraints::procedure_template_constraints::namespace_id,
                ::aps_procedure_template_constraints::procedure_template_constraints::id,
                ::aps_procedure_template_constraints::procedure_template_constraints::procedure_template_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_constraints::procedure_template_id,
                ::aps_procedure_template_constraints::procedure_template_constraints::organization_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_constraints::organization_id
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
    #[diesel(table_name = procedure_template_constraint_arguments)]
    pub struct ProcedureTemplateConstraintArgument {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the argument.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `constraint_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        constraint_namespace_id: ::rosetta_uuid::Uuid,
        /// Constraint taking the argument.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        constraint_id: ::rosetta_uuid::Uuid,
        /// Position of the parameter the argument fills.
        #[infallible]
        position: i32,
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
        /// Template of the constraint.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable passed as the argument, absent for a fixed value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: Option<::rosetta_uuid::Uuid>,
        /// Whether the argument is a fixed value that
        /// `procedure_template_constraint_argument_values` holds.
        #[infallible]
        fixed: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_constraint_arguments::constraint_namespace_id,
        procedure_template_constraint_arguments::constraint_id,
        procedure_template_constraint_arguments::procedure_template_namespace_id,
        procedure_template_constraint_arguments::procedure_template_id,
        procedure_template_constraint_arguments::position,
        procedure_template_constraint_arguments::organization_namespace_id,
        procedure_template_constraint_arguments::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_constraint_arguments::constraint_namespace_id,
        procedure_template_constraint_arguments::constraint_id,
        procedure_template_constraint_arguments::procedure_template_namespace_id,
        procedure_template_constraint_arguments::procedure_template_id,
        procedure_template_constraint_arguments::position,
        procedure_template_constraint_arguments::fixed,
        procedure_template_constraint_arguments::organization_namespace_id,
        procedure_template_constraint_arguments::organization_id
    );
    impl ::diesel_builders::ValidateRecord<
        procedure_template_constraint_arguments::table,
    >
    for <procedure_template_constraint_arguments::table as ::diesel_builders::TableExt>::NewValues {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(variable_namespace_id), Some(variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_constraint_arguments::variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_constraint_arguments::variable_id,
                >>::may_get_column_ref(self),
            ) && (*variable_namespace_id).is_none() != (*variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_constraint_arguments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_constraint_arguments::variable_namespace_id::NAME,
                            crate::procedure_template_constraint_arguments::variable_id::NAME,
                        ],
                        "(variable_namespace_id IS NULL) = (variable_id IS NULL)",
                    ),
                );
            }
            if let (Some(variable_id), Some(fixed)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_constraint_arguments::variable_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_constraint_arguments::fixed,
                >>::may_get_column_ref(self),
            ) && *fixed != (*variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_constraint_arguments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_constraint_arguments::fixed::NAME,
                            crate::procedure_template_constraint_arguments::variable_id::NAME,
                        ],
                        "fixed = (variable_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateConstraintArgument {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateConstraintArgumentKey {
            ProcedureTemplateConstraintArgumentKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_constraint_arguments`.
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
    pub struct ProcedureTemplateConstraintArgumentKey {
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_constraint_arguments` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateConstraintArgumentKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateConstraintArgumentKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateConstraintArgumentKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateConstraintArgumentKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_constraint_arguments::table>
            + ::diesel_builders::SetColumn<
                procedure_template_constraint_arguments::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_constraint_arguments::procedure_template_id,
            > + ::diesel_builders::SetColumn<procedure_template_constraint_arguments::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_constraint_arguments::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateConstraintArgumentKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_constraint_arguments::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_constraint_arguments::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_constraint_arguments::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_constraint_arguments::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateConstraintArgumentKey>
        for (
            procedure_template_constraint_arguments::procedure_template_namespace_id,
            procedure_template_constraint_arguments::procedure_template_id,
            procedure_template_constraint_arguments::namespace_id,
            procedure_template_constraint_arguments::id,
        )
    {
        type Output = <(
            procedure_template_constraint_arguments::procedure_template_namespace_id,
            procedure_template_constraint_arguments::procedure_template_id,
            procedure_template_constraint_arguments::namespace_id,
            procedure_template_constraint_arguments::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateConstraintArgumentKey) -> Self::Output {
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
        procedure_template_constraint_arguments,
        ::aps_procedure_template_constraints::procedure_template_constraints
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_arguments,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_arguments,
        ::aps_quantity_kinds::value_declarations
    );
}
pub use procedure_template_constraint_arguments_model::*;
pub mod procedure_template_constraints_model {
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
    /// A constraint catalog function a run of the template meets at completion.
    #[diesel(
        belongs_to(
            aps_quantity_kinds::CatalogFunction,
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
        foreign_key((catalog_function_id), (::aps_quantity_kinds::catalog_functions::id))
    )]
    #[diesel(table_name = procedure_template_constraints)]
    pub struct ProcedureTemplateConstraint {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the constraint.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template whose runs meet the constraint.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Function the runs meet.
        catalog_function_id: String,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_constraints::namespace_id,
        procedure_template_constraints::id,
        procedure_template_constraints::procedure_template_namespace_id,
        procedure_template_constraints::procedure_template_id,
        procedure_template_constraints::organization_namespace_id,
        procedure_template_constraints::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_constraints::namespace_id,
        procedure_template_constraints::id,
        procedure_template_constraints::procedure_template_namespace_id,
        procedure_template_constraints::procedure_template_id,
        procedure_template_constraints::catalog_function_id,
        procedure_template_constraints::organization_namespace_id,
        procedure_template_constraints::organization_id
    );
    impl ProcedureTemplateConstraint {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateConstraintKey {
            ProcedureTemplateConstraintKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_constraints`.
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
    pub struct ProcedureTemplateConstraintKey {
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_constraints` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateConstraintKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateConstraintKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateConstraintKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateConstraintKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_constraints::table>
            + ::diesel_builders::SetColumn<
                procedure_template_constraints::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_constraints::procedure_template_id>
            + ::diesel_builders::SetColumn<procedure_template_constraints::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_constraints::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateConstraintKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_constraints::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_constraints::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_constraints::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_constraints::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateConstraintKey>
        for (
            procedure_template_constraints::procedure_template_namespace_id,
            procedure_template_constraints::procedure_template_id,
            procedure_template_constraints::namespace_id,
            procedure_template_constraints::id,
        )
    {
        type Output = <(
            procedure_template_constraints::procedure_template_namespace_id,
            procedure_template_constraints::procedure_template_id,
            procedure_template_constraints::namespace_id,
            procedure_template_constraints::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateConstraintKey) -> Self::Output {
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
        procedure_template_constraints,
        ::aps_quantity_kinds::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraints,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_constraints_model::*;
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
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::namespace_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::procedure_template_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::procedure_template_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::required_template_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::required_template_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::required_template_organization_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::required_template_organization_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::organization_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::organization_id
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
                origin_variable_namespace_id,
                origin_variable_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id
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
        pub fn origin_variable_key(&self) -> Option<::aps_quantity_kinds::ValueDeclarationKey> {
            Some(::aps_quantity_kinds::ValueDeclarationKey {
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
            key: ::aps_quantity_kinds::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `required_template_namespace_id`, `required_template_id`,
        /// `origin_variable_namespace_id`, `origin_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn origin_variable_key(mut self, key: ::aps_quantity_kinds::ValueDeclarationKey) -> Self {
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
            key: ::aps_quantity_kinds::ValueDeclarationKey,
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
        ::aps_procedure_template_constraints::procedure_template_origin_conditions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_quantity_kinds::value_declarations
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
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::namespace_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::procedure_template_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::procedure_template_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::catalog_function_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::organization_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_origin_conditions::organization_id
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
                ::aps_procedure_template_constraints::procedure_template_origin_condition_arguments::condition_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_origin_condition_arguments::condition_id,
                ::aps_procedure_template_constraints::procedure_template_origin_condition_arguments::procedure_template_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_origin_condition_arguments::procedure_template_id,
                ::aps_procedure_template_constraints::procedure_template_origin_condition_arguments::position,
                ::aps_procedure_template_constraints::procedure_template_origin_condition_arguments::fixed,
                ::aps_procedure_template_constraints::procedure_template_origin_condition_arguments::organization_namespace_id,
                ::aps_procedure_template_constraints::procedure_template_origin_condition_arguments::organization_id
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
        ::aps_procedure_template_constraints::procedure_template_origin_condition_arguments
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_procedure_template_constraints::procedure_template_origin_conditions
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
            aps_quantity_kinds::CatalogFunction,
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
                ::aps_procedure_template_variables::procedure_template_origin_requirements::namespace_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::procedure_template_namespace_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::procedure_template_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::required_template_namespace_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::required_template_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::required_template_organization_namespace_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::required_template_organization_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::organization_namespace_id,
                ::aps_procedure_template_variables::procedure_template_origin_requirements::organization_id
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
        foreign_key((catalog_function_id), (::aps_quantity_kinds::catalog_functions::id))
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
        ::aps_quantity_kinds::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_conditions,
        ::aps_procedure_template_variables::procedure_template_origin_requirements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_conditions,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_origin_conditions_model::*;
