#![allow(
    ambiguous_glob_reexports,
    reason = "TableModel trait names can collide across tables"
)]
extern crate self as aps_procedure_template_parameters;
pub mod asset_outcome_kinds_model {
    #[derive(Clone, Default, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    /**What happens to an asset flowing through a step once a run of it ended.
`again` runs a repeated step's next iteration, `done` closes the step for
the asset, and `failed` takes the asset out of the parent's flow.*/
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = asset_outcome_kinds)]
    pub struct AssetOutcomeKind {
        ///Outcome name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<asset_outcome_kinds::id>
    for <asset_outcome_kinds::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::asset_outcome_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::asset_outcome_kinds::id::NAME,
                    ),
                );
            }
            if id.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::asset_outcome_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::asset_outcome_kinds::id::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use asset_outcome_kinds_model::*;
pub mod catalog_function_parameters_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel
    )]
    ///A parameter of a catalog function, keyed in the reserved namespace of catalog parameters.
    #[table_model(ancestors(aps_procedure_template_parameters::value_declarations))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(
            aps_procedure_template_parameters::CatalogFunction,
            foreign_key = catalog_function_id
        )
    )]
    #[diesel(
        belongs_to(
            aps_procedure_template_parameters::UnitRule,
            foreign_key = unit_rule_id
        )
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (catalog_function_id),
            (::aps_procedure_template_parameters::catalog_functions::id)
        )
    )]
    #[table_model(
        foreign_key(
            (unit_rule_id),
            (::aps_procedure_template_parameters::unit_rules::id)
        )
    )]
    #[table_model(
        foreign_key(
            (catalog_function_id, unit_position),
            (
                catalog_function_parameters::catalog_function_id,
                catalog_function_parameters::position
            )
        )
    )]
    #[table_model(
        default(
            aps_procedure_template_parameters::value_declarations::table_name_id,
            ::aps_public_table_kind::TableKind::CatalogFunctionParameters
        )
    )]
    #[diesel(table_name = catalog_function_parameters)]
    pub struct CatalogFunctionParameter {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Identifier of the declaration this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Constant `catalog_function_parameters`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        ///Function taking the parameter.
        #[infallible]
        catalog_function_id: String,
        ///Place of the parameter among the parameters of its function.
        #[infallible]
        position: i32,
        ///Name of the parameter.
        name: String,
        ///Label shown for the parameter.
        label: String,
        ///What the parameter receives.
        description: String,
        ///Whether the argument names a property.
        #[table_model(database_default)]
        #[infallible]
        names_property: bool,
        ///How the unit of the argument is judged.
        #[infallible]
        unit_rule_id: String,
        ///Position of the parameter whose unit this parameter follows.
        #[infallible]
        unit_position: Option<i32>,
        ///Whether the argument must be on a ratio scale.
        #[table_model(database_default)]
        #[infallible]
        ratio_scale: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        catalog_function_parameters::catalog_function_id,
        catalog_function_parameters::position
    );
    impl ::diesel_builders::ValidateColumn<catalog_function_parameters::name>
    for <catalog_function_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
    for <catalog_function_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
    for <catalog_function_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
    impl ::diesel_builders::GetColumn<
        aps_procedure_template_parameters::value_declarations::namespace_id,
    > for CatalogFunctionParameter {
        fn get_column_ref(
            &self,
        ) -> &<catalog_function_parameters::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_procedure_template_parameters::value_declarations::id,
    > for CatalogFunctionParameter {
        fn get_column_ref(
            &self,
        ) -> &<catalog_function_parameters::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl CatalogFunctionParameter {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> CatalogFunctionParameterKey {
            CatalogFunctionParameterKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    ///The primary key of a row of `catalog_function_parameters`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct CatalogFunctionParameterKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `catalog_function_parameters` row from one key on its builder.
    pub trait SetCatalogFunctionParameterKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: CatalogFunctionParameterKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<catalog_function_parameters::namespace_id>
            + ::diesel_builders::SetColumn<catalog_function_parameters::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_template_parameters::value_declarations::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_procedure_template_parameters::value_declarations::id,
            >,
    {
        #[inline]
        fn key_ref(&mut self, key: CatalogFunctionParameterKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                catalog_function_parameters::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                catalog_function_parameters::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_template_parameters::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_template_parameters::value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `catalog_function_parameters` row from one key on its builder.
    pub trait TrySetCatalogFunctionParameterKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: CatalogFunctionParameterKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: CatalogFunctionParameterKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetCatalogFunctionParameterKey for T
    where
        T: ::diesel::associations::HasTable<Table = catalog_function_parameters::table>
            + ::diesel_builders::TrySetColumn<catalog_function_parameters::namespace_id>
            + ::diesel_builders::TrySetColumn<catalog_function_parameters::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_template_parameters::value_declarations::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_template_parameters::value_declarations::id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                catalog_function_parameters::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                catalog_function_parameters::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_template_parameters::value_declarations::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_template_parameters::value_declarations::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CatalogFunctionParameterKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                catalog_function_parameters::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                catalog_function_parameters::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_template_parameters::value_declarations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_template_parameters::value_declarations::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CatalogFunctionParameterKey>
    for ::aps_procedure_template_parameters::ValueDeclarationKey {
        #[inline]
        fn from(key: CatalogFunctionParameterKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<CatalogFunctionParameterKey>
    for (catalog_function_parameters::namespace_id, catalog_function_parameters::id) {
        type Output = <(
            catalog_function_parameters::namespace_id,
            catalog_function_parameters::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: CatalogFunctionParameterKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_function_parameters,
        ::aps_procedure_template_parameters::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_function_parameters, ::aps_procedure_template_parameters::unit_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_function_parameters,
        ::aps_procedure_template_parameters::value_declarations
    );
}
pub use catalog_function_parameters_model::*;
pub mod catalog_function_uses_model {
    #[derive(Clone, Default, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///When a catalog function is evaluated.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = catalog_function_uses)]
    pub struct CatalogFunctionUse {
        ///Use name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<catalog_function_uses::id>
    for <catalog_function_uses::table as ::diesel_builders::TableExt>::NewValues {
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
    #[derive(Clone, Default, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel
    )]
    /**Function that templates and models call, written with its rows by the
migration that adds it.*/
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(
            aps_procedure_template_parameters::ValueKind,
            foreign_key = result_kind_id
        )
    )]
    #[diesel(
        belongs_to(
            aps_procedure_template_parameters::CatalogFunctionUse,
            foreign_key = use_id
        )
    )]
    #[diesel(
        belongs_to(
            aps_procedure_template_parameters::UnitRule,
            foreign_key = result_unit_rule_id
        )
    )]
    #[table_model(
        foreign_key(
            (result_kind_id),
            (::aps_procedure_template_parameters::value_kinds::id)
        )
    )]
    #[table_model(
        foreign_key(
            (use_id),
            (::aps_procedure_template_parameters::catalog_function_uses::id)
        )
    )]
    #[table_model(
        foreign_key(
            (result_unit_rule_id),
            (::aps_procedure_template_parameters::unit_rules::id)
        )
    )]
    #[diesel(table_name = catalog_functions)]
    pub struct CatalogFunction {
        ///Function name, which is the name of its SQL function.
        id: String,
        ///Kind of the result.
        #[infallible]
        result_kind_id: String,
        ///When the function is evaluated.
        #[infallible]
        use_id: String,
        ///Name the app lists the function by.
        label: String,
        ///What the function holds or computes, as the app shows it.
        description: String,
        ///Unit rule of a number result.
        #[infallible]
        result_unit_rule_id: Option<String>,
        /**Position of the number parameter whose unit a result under the rule
`parameter` takes.*/
        #[infallible]
        result_unit_position: Option<i32>,
    }
    impl ::diesel_builders::ValidateColumn<catalog_functions::id>
    for <catalog_functions::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_functions::id::NAME,
                    ),
                );
            }
            if id.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_functions::id::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<catalog_functions::label>
    for <catalog_functions::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(label: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if label.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_functions::label::NAME,
                    ),
                );
            }
            if label.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_functions::label::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<catalog_functions::description>
    for <catalog_functions::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_functions::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 4096usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::catalog_functions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::catalog_functions::description::NAME,
                        4096usize,
                    ),
                );
            }
            Ok(())
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_functions, ::aps_procedure_template_parameters::catalog_function_uses
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_functions, ::aps_procedure_template_parameters::unit_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_functions, ::aps_procedure_template_parameters::value_kinds
    );
}
pub use catalog_functions_model::*;
pub mod declaration_choices_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///One choice a declaration of kind `choice` offers.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (resource_namespace_id, resource_id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                declaration_namespace_id,
                declaration_id,
                declaration_value_kind_id,
                declaration_storage_id,
                resource_namespace_id,
                resource_id
            ),
            (
                ::aps_procedure_template_parameters::value_declarations::namespace_id,
                ::aps_procedure_template_parameters::value_declarations::id,
                ::aps_procedure_template_parameters::value_declarations::value_kind_id,
                ::aps_procedure_template_parameters::value_declarations::storage_id,
                ::aps_procedure_template_parameters::value_declarations::resource_namespace_id,
                ::aps_procedure_template_parameters::value_declarations::resource_id
            )
        )
    )]
    #[diesel(table_name = declaration_choices)]
    pub struct DeclarationChoice {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Identifier of the choice.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `declaration_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_namespace_id: ::rosetta_uuid::Uuid,
        ///Declaration offering the choice.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_id: ::rosetta_uuid::Uuid,
        ///Constant `choice`, the kind of `declaration_id`.
        #[table_model(generated)]
        declaration_value_kind_id: String,
        ///Constant `text`, the storage of `declaration_id`.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        declaration_storage_id: ::aps_public_value_storage::ValueStorage,
        ///Namespace of `resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        ///Resource owning the declaration.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        ///Text of the choice.
        choice: String,
        ///Place of the choice among the choices of its declaration.
        #[infallible]
        position: i32,
        ///Whether the choice is proposed when none is given.
        #[table_model(database_default)]
        #[infallible]
        is_default: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        declaration_choices::declaration_namespace_id,
        declaration_choices::declaration_id, declaration_choices::choice
    );
    ::diesel_builders::prelude::unique_index!(
        declaration_choices::declaration_namespace_id,
        declaration_choices::declaration_id, declaration_choices::position
    );
    impl ::diesel_builders::ValidateColumn<declaration_choices::choice>
    for <declaration_choices::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(choice: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if choice.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::declaration_choices::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::declaration_choices::choice::NAME,
                    ),
                );
            }
            if choice.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::declaration_choices::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::declaration_choices::choice::NAME,
                        255usize,
                    ),
                );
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
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `resources` row that foreign key `declaration_choices (resource_namespace_id, resource_id) REFERENCES resources (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn resource_key(&self) -> ::aps_resources::ResourceKey {
            ::aps_resources::ResourceKey {
                namespace_id: self.resource_namespace_id,
                id: self.resource_id,
            }
        }
    }
    ///The primary key of a row of `declaration_choices`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct DeclarationChoiceKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `declaration_choices` row from one key on its builder.
    pub trait SetDeclarationChoiceKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DeclarationChoiceKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<declaration_choices::namespace_id>
            + ::diesel_builders::SetColumn<declaration_choices::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DeclarationChoiceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                declaration_choices::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                declaration_choices::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `declaration_choices` row from one key on its builder.
    pub trait TrySetDeclarationChoiceKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: DeclarationChoiceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: DeclarationChoiceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDeclarationChoiceKey for T
    where
        T: ::diesel::associations::HasTable<Table = declaration_choices::table>
            + ::diesel_builders::TrySetColumn<declaration_choices::namespace_id>
            + ::diesel_builders::TrySetColumn<declaration_choices::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                declaration_choices::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<declaration_choices::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: DeclarationChoiceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                declaration_choices::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                declaration_choices::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<DeclarationChoiceKey>
    for (declaration_choices::namespace_id, declaration_choices::id) {
        type Output = <(
            declaration_choices::namespace_id,
            declaration_choices::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: DeclarationChoiceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `resource_namespace_id, resource_id` columns of a `declaration_choices` row from one key on its builder.
    pub trait SetDeclarationChoiceResourceKey: Sized {
        ///Sets `resource_namespace_id`, `resource_id` from `key`.
        fn resource_key_ref(&mut self, key: ::aps_resources::ResourceKey) -> &mut Self;
        ///Sets `resource_namespace_id`, `resource_id` from `key`.
        #[inline]
        #[must_use]
        fn resource_key(mut self, key: ::aps_resources::ResourceKey) -> Self {
            self.resource_key_ref(key);
            self
        }
    }
    impl<T> SetDeclarationChoiceResourceKey for T
    where
        T: ::diesel_builders::SetColumn<declaration_choices::resource_namespace_id>
            + ::diesel_builders::SetColumn<declaration_choices::resource_id>,
    {
        #[inline]
        fn resource_key_ref(&mut self, key: ::aps_resources::ResourceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                declaration_choices::resource_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                declaration_choices::resource_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `resource_namespace_id, resource_id` columns of a `declaration_choices` row from one key on its builder.
    pub trait TrySetDeclarationChoiceResourceKey: Sized {
        ///Checks and sets `resource_namespace_id`, `resource_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_resource_key_ref(
            &mut self,
            key: ::aps_resources::ResourceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `resource_namespace_id`, `resource_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_resource_key(
            mut self,
            key: ::aps_resources::ResourceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_resource_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDeclarationChoiceResourceKey for T
    where
        T: ::diesel_builders::TrySetColumn<declaration_choices::resource_namespace_id>
            + ::diesel_builders::TrySetColumn<declaration_choices::resource_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                declaration_choices::resource_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                declaration_choices::resource_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_resource_key_ref(
            &mut self,
            key: ::aps_resources::ResourceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                declaration_choices::resource_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                declaration_choices::resource_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        declaration_choices, ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        declaration_choices, ::aps_procedure_template_parameters::value_declarations
    );
}
pub use declaration_choices_model::*;
pub mod model_property_declarations_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///A property a model declares for itself or for its assets.
    #[table_model(ancestors(aps_procedure_template_parameters::value_declarations))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (model_namespace_id, model_id),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id
            )
        )
    )]
    #[table_model(
        default(
            aps_procedure_template_parameters::value_declarations::table_name_id,
            ::aps_public_table_kind::TableKind::ModelPropertyDeclarations
        )
    )]
    #[diesel(table_name = model_property_declarations)]
    pub struct ModelPropertyDeclaration {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Identifier of the declaration this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Constant `model_property_declarations`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        ///Namespace of `model_id`.
        #[same_as(
            aps_procedure_template_parameters::value_declarations::resource_namespace_id
        )]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_namespace_id: ::rosetta_uuid::Uuid,
        ///Model declaring the property, which owns the declaration.
        #[same_as(aps_procedure_template_parameters::value_declarations::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_id: ::rosetta_uuid::Uuid,
        ///Name of the property.
        name: String,
        ///What the property describes.
        description: Option<String>,
        ///Whether each asset of the model holds its own value.
        #[table_model(database_default)]
        #[infallible]
        applies_to_assets: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        model_property_declarations::model_namespace_id,
        model_property_declarations::model_id, model_property_declarations::name
    );
    impl ::diesel_builders::ValidateColumn<model_property_declarations::name>
    for <model_property_declarations::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::model_property_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::model_property_declarations::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::model_property_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::model_property_declarations::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<model_property_declarations::description>
    for <model_property_declarations::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::model_property_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::model_property_declarations::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::model_property_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::model_property_declarations::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_procedure_template_parameters::value_declarations::namespace_id,
    > for ModelPropertyDeclaration {
        fn get_column_ref(
            &self,
        ) -> &<model_property_declarations::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<
        aps_procedure_template_parameters::value_declarations::id,
    > for ModelPropertyDeclaration {
        fn get_column_ref(
            &self,
        ) -> &<model_property_declarations::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ModelPropertyDeclaration {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ModelPropertyDeclarationKey {
            ModelPropertyDeclarationKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `asset_models` row that foreign key `model_property_declarations (model_namespace_id, model_id) REFERENCES asset_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn model_key(&self) -> ::aps_resources::AssetModelKey {
            ::aps_resources::AssetModelKey {
                namespace_id: self.model_namespace_id,
                id: self.model_id,
            }
        }
    }
    ///The primary key of a row of `model_property_declarations`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct ModelPropertyDeclarationKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `model_property_declarations` row from one key on its builder.
    pub trait SetModelPropertyDeclarationKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ModelPropertyDeclarationKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ModelPropertyDeclarationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetModelPropertyDeclarationKey for T
    where
        T: ::diesel::associations::HasTable<Table = model_property_declarations::table>
            + ::diesel_builders::SetColumn<model_property_declarations::namespace_id>
            + ::diesel_builders::SetColumn<model_property_declarations::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_template_parameters::value_declarations::namespace_id,
            >
            + ::diesel_builders::SetColumn<
                ::aps_procedure_template_parameters::value_declarations::id,
            >,
    {
        #[inline]
        fn key_ref(&mut self, key: ModelPropertyDeclarationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                model_property_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                model_property_declarations::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_template_parameters::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_template_parameters::value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `model_property_declarations` row from one key on its builder.
    pub trait TrySetModelPropertyDeclarationKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: ModelPropertyDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: ModelPropertyDeclarationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetModelPropertyDeclarationKey for T
    where
        T: ::diesel::associations::HasTable<Table = model_property_declarations::table>
            + ::diesel_builders::TrySetColumn<model_property_declarations::namespace_id>
            + ::diesel_builders::TrySetColumn<model_property_declarations::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_template_parameters::value_declarations::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_template_parameters::value_declarations::id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                model_property_declarations::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                model_property_declarations::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_template_parameters::value_declarations::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_template_parameters::value_declarations::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ModelPropertyDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                model_property_declarations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                model_property_declarations::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_template_parameters::value_declarations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_template_parameters::value_declarations::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<ModelPropertyDeclarationKey>
    for ::aps_procedure_template_parameters::ValueDeclarationKey {
        #[inline]
        fn from(key: ModelPropertyDeclarationKey) -> Self {
            Self {
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<ModelPropertyDeclarationKey>
    for (model_property_declarations::namespace_id, model_property_declarations::id) {
        type Output = <(
            model_property_declarations::namespace_id,
            model_property_declarations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ModelPropertyDeclarationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `model_namespace_id, model_id` columns of a `model_property_declarations` row from one key on its builder.
    pub trait SetModelPropertyDeclarationModelKey: Sized {
        ///Sets `model_namespace_id`, `model_id` from `key`.
        fn model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self;
        ///Sets `model_namespace_id`, `model_id` from `key`.
        #[inline]
        #[must_use]
        fn model_key(mut self, key: ::aps_resources::AssetModelKey) -> Self {
            self.model_key_ref(key);
            self
        }
    }
    impl<T> SetModelPropertyDeclarationModelKey for T
    where
        T: ::diesel_builders::SetColumn<model_property_declarations::model_namespace_id>
            + ::diesel_builders::SetColumn<model_property_declarations::model_id>,
    {
        #[inline]
        fn model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                model_property_declarations::model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                model_property_declarations::model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `model_namespace_id, model_id` columns of a `model_property_declarations` row from one key on its builder.
    pub trait TrySetModelPropertyDeclarationModelKey: Sized {
        ///Checks and sets `model_namespace_id`, `model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `model_namespace_id`, `model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_model_key(
            mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetModelPropertyDeclarationModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                model_property_declarations::model_namespace_id,
            > + ::diesel_builders::TrySetColumn<model_property_declarations::model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                model_property_declarations::model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                model_property_declarations::model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                model_property_declarations::model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                model_property_declarations::model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_declarations, ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_declarations,
        ::aps_procedure_template_parameters::value_declarations
    );
}
pub use model_property_declarations_model::*;
pub mod parameter_value_kinds_model {
    #[derive(Clone, Default, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Kind of value a procedure template parameter takes.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = parameter_value_kinds)]
    pub struct ParameterValueKind {
        ///Kind name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<parameter_value_kinds::id>
    for <parameter_value_kinds::table as ::diesel_builders::TableExt>::NewValues {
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
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    /**A value the evaluation of a choice read for one of its step's decision
variables, as the device uploaded it with the run.*/
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        primary_key(
            run_namespace_id,
            run_id,
            flowing_binding_namespace_id,
            flowing_binding_id,
            variable_namespace_id,
            variable_id,
            organization_namespace_id,
            organization_id
        )
    )]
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
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id,
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::archived
            )
        )
    )]
    #[diesel(table_name = procedure_asset_choice_inputs)]
    pub struct ProcedureAssetChoiceInput {
        ///Namespace of `run_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_namespace_id: ::rosetta_uuid::Uuid,
        ///Run of the choice.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_id: ::rosetta_uuid::Uuid,
        ///Namespace of `flowing_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        ///Parent run's binding the choice was made for.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_id: ::rosetta_uuid::Uuid,
        ///Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        ///Step of the choice.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        ///Namespace of `variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        ///Decision variable of the step the value was read for.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///connetto organization owning the run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Kind of the variable's value.
        #[infallible]
        value_kind_id: String,
        ///Value of a number variable.
        number_value: Option<f64>,
        ///Value of a text variable.
        text_value: Option<String>,
        ///Value of a boolean variable.
        #[infallible]
        boolean_value: Option<bool>,
        ///Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_asset_choice_inputs::number_value>
    for <procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if number_value
                .partial_cmp(&f64::NEG_INFINITY)
                .is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_asset_choice_inputs::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if number_value
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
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
    for <procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::NewValues {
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
    for <procedure_asset_choice_inputs::table as ::diesel_builders::TableExt>::NewValues {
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
    ///The primary key of a row of `procedure_asset_choice_inputs`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct ProcedureAssetChoiceInputKey {
        ///The `run_namespace_id` column of the key.
        pub run_namespace_id: ::rosetta_uuid::Uuid,
        ///The `run_id` column of the key.
        pub run_id: ::rosetta_uuid::Uuid,
        ///The `flowing_binding_namespace_id` column of the key.
        pub flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        ///The `flowing_binding_id` column of the key.
        pub flowing_binding_id: ::rosetta_uuid::Uuid,
        ///The `variable_namespace_id` column of the key.
        pub variable_namespace_id: ::rosetta_uuid::Uuid,
        ///The `variable_id` column of the key.
        pub variable_id: ::rosetta_uuid::Uuid,
        ///The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        ///The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `procedure_asset_choice_inputs` row from one key on its builder.
    pub trait SetProcedureAssetChoiceInputKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureAssetChoiceInputKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<
                procedure_asset_choice_inputs::run_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_asset_choice_inputs::run_id>
            + ::diesel_builders::SetColumn<
                procedure_asset_choice_inputs::flowing_binding_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_choice_inputs::flowing_binding_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_choice_inputs::variable_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_asset_choice_inputs::variable_id>
            + ::diesel_builders::SetColumn<
                procedure_asset_choice_inputs::organization_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_choice_inputs::organization_id,
            >,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureAssetChoiceInputKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::run_namespace_id,
            >::set_column(self, key.run_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::run_id,
            >::set_column(self, key.run_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::flowing_binding_namespace_id,
            >::set_column(self, key.flowing_binding_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::flowing_binding_id,
            >::set_column(self, key.flowing_binding_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::variable_namespace_id,
            >::set_column(self, key.variable_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::variable_id,
            >::set_column(self, key.variable_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choice_inputs::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    ///Checks and sets the primary key of a `procedure_asset_choice_inputs` row from one key on its builder.
    pub trait TrySetProcedureAssetChoiceInputKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetChoiceInputKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<
                procedure_asset_choice_inputs::run_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_asset_choice_inputs::run_id>
            + ::diesel_builders::TrySetColumn<
                procedure_asset_choice_inputs::flowing_binding_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_choice_inputs::flowing_binding_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_choice_inputs::variable_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<procedure_asset_choice_inputs::variable_id>
            + ::diesel_builders::TrySetColumn<
                procedure_asset_choice_inputs::organization_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_choice_inputs::organization_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choice_inputs::run_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choice_inputs::run_id,
            >>::Error,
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
        ::validation_errors::ValidationError: From<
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
    ) {
        type Output = <(
            procedure_asset_choice_inputs::run_namespace_id,
            procedure_asset_choice_inputs::run_id,
            procedure_asset_choice_inputs::flowing_binding_namespace_id,
            procedure_asset_choice_inputs::flowing_binding_id,
            procedure_asset_choice_inputs::variable_namespace_id,
            procedure_asset_choice_inputs::variable_id,
            procedure_asset_choice_inputs::organization_namespace_id,
            procedure_asset_choice_inputs::organization_id,
        ) as ::diesel::expression_methods::EqAll<
            (
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            ),
        >>::Output;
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
        procedure_asset_choice_inputs, ::aps_procedures::procedures
    );
}
pub use procedure_asset_choice_inputs_model::*;
pub mod procedure_asset_choices_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    /**The alternative a run of an alternative step took for an asset flowing
through it, with the alternative the step's expressions proposed on the
device and why the performer took another. No proposal means the
expressions did not reduce to one alternative.*/
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        primary_key(
            run_namespace_id,
            run_id,
            flowing_binding_namespace_id,
            flowing_binding_id,
            organization_namespace_id,
            organization_id
        )
    )]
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
                ::aps_resources::procedure_template_step_alternatives::step_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::step_id,
                ::aps_resources::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::parent_template_id,
                ::aps_resources::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::child_template_id,
                ::aps_resources::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::organization_id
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
                ::aps_resources::procedure_template_step_alternatives::step_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::step_id,
                ::aps_resources::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::parent_template_id,
                ::aps_resources::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::child_template_id,
                ::aps_resources::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::organization_id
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
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id,
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::archived
            )
        )
    )]
    #[diesel(table_name = procedure_asset_choices)]
    pub struct ProcedureAssetChoice {
        ///Namespace of `run_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_namespace_id: ::rosetta_uuid::Uuid,
        ///Run of the step that took the asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_id: ::rosetta_uuid::Uuid,
        ///Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        ///Parent run the asset flows through.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        ///Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        ///Step of the parent's template the run performs.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        ///Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Template of the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        ///Namespace of `chosen_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Alternative the run took, its template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_id: ::rosetta_uuid::Uuid,
        ///Namespace of `flowing_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        ///Parent run's binding of the asset in the step's flow slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///connetto organization owning the runs.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `proposed_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        proposed_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        ///Alternative the step's expressions proposed for the asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        proposed_template_id: Option<::rosetta_uuid::Uuid>,
        ///Why the performer took another alternative than the proposed one.
        override_reason: Option<String>,
        ///Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_asset_choices::run_namespace_id, procedure_asset_choices::run_id,
        procedure_asset_choices::flowing_binding_namespace_id,
        procedure_asset_choices::flowing_binding_id,
        procedure_asset_choices::step_namespace_id, procedure_asset_choices::step_id,
        procedure_asset_choices::organization_namespace_id,
        procedure_asset_choices::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_asset_choices::override_reason>
    for <procedure_asset_choices::table as ::diesel_builders::TableExt>::NewValues {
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
    for <procedure_asset_choices::table as ::diesel_builders::TableExt>::NewValues {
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
            )
                && (*proposed_template_namespace_id).is_none()
                    != (*proposed_template_id).is_none()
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
            ) = (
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
    ///The primary key of a row of `procedure_asset_choices`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct ProcedureAssetChoiceKey {
        ///The `run_namespace_id` column of the key.
        pub run_namespace_id: ::rosetta_uuid::Uuid,
        ///The `run_id` column of the key.
        pub run_id: ::rosetta_uuid::Uuid,
        ///The `flowing_binding_namespace_id` column of the key.
        pub flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        ///The `flowing_binding_id` column of the key.
        pub flowing_binding_id: ::rosetta_uuid::Uuid,
        ///The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        ///The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `procedure_asset_choices` row from one key on its builder.
    pub trait SetProcedureAssetChoiceKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureAssetChoiceKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<
                procedure_asset_choices::flowing_binding_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_asset_choices::flowing_binding_id>
            + ::diesel_builders::SetColumn<
                procedure_asset_choices::organization_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_asset_choices::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureAssetChoiceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_asset_choices::run_namespace_id,
            >::set_column(self, key.run_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choices::run_id,
            >::set_column(self, key.run_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choices::flowing_binding_namespace_id,
            >::set_column(self, key.flowing_binding_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choices::flowing_binding_id,
            >::set_column(self, key.flowing_binding_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choices::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_choices::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    ///Checks and sets the primary key of a `procedure_asset_choices` row from one key on its builder.
    pub trait TrySetProcedureAssetChoiceKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetChoiceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<
                procedure_asset_choices::flowing_binding_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_choices::flowing_binding_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_choices::organization_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<procedure_asset_choices::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choices::run_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choices::run_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choices::flowing_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choices::flowing_binding_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choices::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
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
            ::diesel_builders::TrySetColumn::<
                procedure_asset_choices::run_id,
            >::try_set_column(self, key.run_id)?;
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
    ) {
        type Output = <(
            procedure_asset_choices::run_namespace_id,
            procedure_asset_choices::run_id,
            procedure_asset_choices::flowing_binding_namespace_id,
            procedure_asset_choices::flowing_binding_id,
            procedure_asset_choices::organization_namespace_id,
            procedure_asset_choices::organization_id,
        ) as ::diesel::expression_methods::EqAll<
            (
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            ),
        >>::Output;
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
        procedure_asset_choices, ::aps_assets::procedure_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choices, ::aps_resources::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choices, ::aps_procedures::procedures
    );
}
pub use procedure_asset_choices_model::*;
pub mod procedure_asset_outcome_inputs_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    /**A value a decision read for one of its step's decision variables, as the
device uploaded it with the outcome.*/
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        primary_key(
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
        )
    )]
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
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id,
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::archived
            )
        )
    )]
    #[diesel(table_name = procedure_asset_outcome_inputs)]
    pub struct ProcedureAssetOutcomeInput {
        ///Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        ///Parent run of the outcome.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        ///Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        ///Deciding step of the outcome.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        ///Namespace of `flowing_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        ///Parent run's binding the outcome decides.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_id: ::rosetta_uuid::Uuid,
        ///Iteration the outcome ends.
        #[infallible]
        iteration: i64,
        ///Namespace of `variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        ///Decision variable of the step the value was read for.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Kind of the variable's value.
        #[infallible]
        value_kind_id: String,
        ///Value of a number variable.
        number_value: Option<f64>,
        ///Value of a text variable.
        text_value: Option<String>,
        ///Value of a boolean variable.
        #[infallible]
        boolean_value: Option<bool>,
        ///Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_asset_outcome_inputs::number_value>
    for <procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if number_value
                .partial_cmp(&f64::NEG_INFINITY)
                .is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_asset_outcome_inputs::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if number_value
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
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
    for <procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::NewValues {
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
    for <procedure_asset_outcome_inputs::table as ::diesel_builders::TableExt>::NewValues {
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
        ///Returns the key of the `procedure_asset_outcomes` row that foreign key `procedure_asset_outcome_inputs (parent_procedure_namespace_id, parent_procedure_id, step_namespace_id, step_id, flowing_binding_namespace_id, flowing_binding_id, iteration, organization_namespace_id, organization_id) REFERENCES procedure_asset_outcomes (parent_procedure_namespace_id, parent_procedure_id, step_namespace_id, step_id, flowing_binding_namespace_id, flowing_binding_id, iteration, organization_namespace_id, organization_id)` references.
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
    ///The primary key of a row of `procedure_asset_outcome_inputs`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct ProcedureAssetOutcomeInputKey {
        ///The `parent_procedure_namespace_id` column of the key.
        pub parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        ///The `parent_procedure_id` column of the key.
        pub parent_procedure_id: ::rosetta_uuid::Uuid,
        ///The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        ///The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        ///The `flowing_binding_namespace_id` column of the key.
        pub flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        ///The `flowing_binding_id` column of the key.
        pub flowing_binding_id: ::rosetta_uuid::Uuid,
        ///The `iteration` column of the key.
        pub iteration: i64,
        ///The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        ///The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
        ///The `variable_namespace_id` column of the key.
        pub variable_namespace_id: ::rosetta_uuid::Uuid,
        ///The `variable_id` column of the key.
        pub variable_id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `procedure_asset_outcome_inputs` row from one key on its builder.
    pub trait SetProcedureAssetOutcomeInputKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureAssetOutcomeInputKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureAssetOutcomeInputKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureAssetOutcomeInputKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_asset_outcome_inputs::table,
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::parent_procedure_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::parent_procedure_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::step_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::step_id>
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::flowing_binding_id,
            > + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::iteration>
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::organization_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::organization_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::variable_namespace_id,
            >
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
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::step_id,
            >::set_column(self, key.step_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            >::set_column(self, key.flowing_binding_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::flowing_binding_id,
            >::set_column(self, key.flowing_binding_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::iteration,
            >::set_column(self, key.iteration);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::organization_id,
            >::set_column(self, key.organization_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::variable_namespace_id,
            >::set_column(self, key.variable_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::variable_id,
            >::set_column(self, key.variable_id);
            self
        }
    }
    ///Checks and sets the primary key of a `procedure_asset_outcome_inputs` row from one key on its builder.
    pub trait TrySetProcedureAssetOutcomeInputKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetOutcomeInputKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
    ) {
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
        ) as ::diesel::expression_methods::EqAll<
            (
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
            ),
        >>::Output;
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
    ///Sets the `parent_procedure_namespace_id, parent_procedure_id, step_namespace_id, step_id, flowing_binding_namespace_id, flowing_binding_id, iteration, organization_namespace_id, organization_id` columns of a `procedure_asset_outcome_inputs` row from one key on its builder.
    pub trait SetProcedureAssetOutcomeInputProcedureAssetOutcomeKey: Sized {
        ///Sets `parent_procedure_namespace_id`, `parent_procedure_id`, `step_namespace_id`, `step_id`, `flowing_binding_namespace_id`, `flowing_binding_id`, `iteration`, `organization_namespace_id`, `organization_id` from `key`.
        fn procedure_asset_outcome_key_ref(
            &mut self,
            key: ::aps_procedure_template_parameters::ProcedureAssetOutcomeKey,
        ) -> &mut Self;
        ///Sets `parent_procedure_namespace_id`, `parent_procedure_id`, `step_namespace_id`, `step_id`, `flowing_binding_namespace_id`, `flowing_binding_id`, `iteration`, `organization_namespace_id`, `organization_id` from `key`.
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
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::parent_procedure_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::step_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::step_id>
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::flowing_binding_id,
            > + ::diesel_builders::SetColumn<procedure_asset_outcome_inputs::iteration>
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::organization_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_asset_outcome_inputs::organization_id,
            >,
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
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::step_id,
            >::set_column(self, key.step_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::flowing_binding_namespace_id,
            >::set_column(self, key.flowing_binding_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::flowing_binding_id,
            >::set_column(self, key.flowing_binding_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::iteration,
            >::set_column(self, key.iteration);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcome_inputs::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    ///Checks and sets the `parent_procedure_namespace_id, parent_procedure_id, step_namespace_id, step_id, flowing_binding_namespace_id, flowing_binding_id, iteration, organization_namespace_id, organization_id` columns of a `procedure_asset_outcome_inputs` row from one key on its builder.
    pub trait TrySetProcedureAssetOutcomeInputProcedureAssetOutcomeKey: Sized {
        ///Checks and sets `parent_procedure_namespace_id`, `parent_procedure_id`, `step_namespace_id`, `step_id`, `flowing_binding_namespace_id`, `flowing_binding_id`, `iteration`, `organization_namespace_id`, `organization_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_procedure_asset_outcome_key_ref(
            &mut self,
            key: ::aps_procedure_template_parameters::ProcedureAssetOutcomeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `parent_procedure_namespace_id`, `parent_procedure_id`, `step_namespace_id`, `step_id`, `flowing_binding_namespace_id`, `flowing_binding_id`, `iteration`, `organization_namespace_id`, `organization_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
        procedure_asset_outcome_inputs, ::aps_procedures::procedures
    );
}
pub use procedure_asset_outcome_inputs_model::*;
pub mod procedure_asset_outcomes_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel
    )]
    /**What became of an asset flowing through a step under a parent run, at one
iteration of the step. `again` sends the asset into the next iteration of
a repeated step, `done` closes the step for it, and `failed` takes it out
of the parent's flow. An outcome decided when a run completed names that
run, and an asset failing outside a run names none.*/
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = decided_by_id))]
    #[diesel(
        primary_key(
            parent_procedure_namespace_id,
            parent_procedure_id,
            step_namespace_id,
            step_id,
            flowing_binding_namespace_id,
            flowing_binding_id,
            iteration,
            organization_namespace_id,
            organization_id
        )
    )]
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
                ::aps_resources::procedure_template_steps::namespace_id,
                ::aps_resources::procedure_template_steps::id,
                ::aps_resources::procedure_template_steps::parent_template_namespace_id,
                ::aps_resources::procedure_template_steps::parent_template_id,
                ::aps_resources::procedure_template_steps::organization_namespace_id,
                ::aps_resources::procedure_template_steps::organization_id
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
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id,
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::archived
            )
        )
    )]
    #[diesel(table_name = procedure_asset_outcomes)]
    pub struct ProcedureAssetOutcome {
        ///Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        ///Parent run the asset flows through.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        ///Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        ///Step of the parent's template the asset flows through.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        ///Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Template of the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        ///Namespace of `flowing_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        ///Parent run's binding of the asset in the step's flow slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_id: ::rosetta_uuid::Uuid,
        ///Iteration of the step the outcome ends.
        iteration: i64,
        ///Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///`again`, `done` or `failed`.
        #[infallible]
        outcome_id: String,
        ///Namespace of `run_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_namespace_id: Option<::rosetta_uuid::Uuid>,
        ///Completed run of the step whose assets the outcome decides.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_id: Option<::rosetta_uuid::Uuid>,
        ///Outcome the step's decision expression proposed on the device.
        #[infallible]
        proposed_outcome_id: Option<String>,
        ///Why the performer decided otherwise than the proposal.
        override_reason: Option<String>,
        ///Free-text note, the reason of a failure.
        note: Option<String>,
        ///connetto user who decided.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_id: Option<::rosetta_uuid::Uuid>,
        ///Namespace of `decided_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        ///App installation that decided.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /**When the outcome was decided, by the clock of the device that recorded
it, under the same bound as a procedure's times.*/
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        decided_at: ::rosetta_utc::TimestampUTC,
        ///Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_asset_outcomes::iteration>
    for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues {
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
    for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues {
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
    for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues {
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
    for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            decided_at: &::rosetta_utc::TimestampUTC,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *decided_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now()
                        + ::core::time::Duration::from_secs(300),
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
    for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues {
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
            if let (
                Some(decided_by_installation_namespace_id),
                Some(decided_by_installation_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::decided_by_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::decided_by_installation_id,
                >>::may_get_column_ref(self),
            )
                && (*decided_by_installation_namespace_id).is_none()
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
            if let (Some(decided_by_id), Some(decided_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::decided_by_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::decided_by_installation_id,
                >>::may_get_column_ref(self),
            ) && (*decided_by_id).is_some() == (*decided_by_installation_id).is_some()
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
    ///The primary key of a row of `procedure_asset_outcomes`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct ProcedureAssetOutcomeKey {
        ///The `parent_procedure_namespace_id` column of the key.
        pub parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        ///The `parent_procedure_id` column of the key.
        pub parent_procedure_id: ::rosetta_uuid::Uuid,
        ///The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        ///The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        ///The `flowing_binding_namespace_id` column of the key.
        pub flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        ///The `flowing_binding_id` column of the key.
        pub flowing_binding_id: ::rosetta_uuid::Uuid,
        ///The `iteration` column of the key.
        pub iteration: i64,
        ///The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        ///The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `procedure_asset_outcomes` row from one key on its builder.
    pub trait SetProcedureAssetOutcomeKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureAssetOutcomeKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<
                procedure_asset_outcomes::parent_procedure_namespace_id,
            >
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::parent_procedure_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::step_id>
            + ::diesel_builders::SetColumn<
                procedure_asset_outcomes::flowing_binding_namespace_id,
            >
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::flowing_binding_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::iteration>
            + ::diesel_builders::SetColumn<
                procedure_asset_outcomes::organization_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_asset_outcomes::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureAssetOutcomeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::parent_procedure_namespace_id,
            >::set_column(self, key.parent_procedure_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::parent_procedure_id,
            >::set_column(self, key.parent_procedure_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::step_id,
            >::set_column(self, key.step_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::flowing_binding_namespace_id,
            >::set_column(self, key.flowing_binding_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::flowing_binding_id,
            >::set_column(self, key.flowing_binding_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::iteration,
            >::set_column(self, key.iteration);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    ///Checks and sets the primary key of a `procedure_asset_outcomes` row from one key on its builder.
    pub trait TrySetProcedureAssetOutcomeKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetOutcomeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcomes::parent_procedure_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcomes::parent_procedure_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcomes::step_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcomes::flowing_binding_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcomes::flowing_binding_id,
            > + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::iteration>
            + ::diesel_builders::TrySetColumn<
                procedure_asset_outcomes::organization_namespace_id,
            >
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcomes::step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcomes::step_id,
            >>::Error,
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
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcomes::iteration,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcomes::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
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
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::step_id,
            >::try_set_column(self, key.step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::flowing_binding_namespace_id,
            >::try_set_column(self, key.flowing_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::flowing_binding_id,
            >::try_set_column(self, key.flowing_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::iteration,
            >::try_set_column(self, key.iteration)?;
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
    ) {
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
        ) as ::diesel::expression_methods::EqAll<
            (
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                i64,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            ),
        >>::Output;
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
        procedure_asset_outcomes, ::aps_users::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_procedure_template_parameters::asset_outcome_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes, ::aps_assets::procedure_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes, ::aps_resources::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes, ::aps_procedures::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes, ::aps_users::users
    );
}
pub use procedure_asset_outcomes_model::*;
pub mod procedure_parameter_values_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    /**The value a procedure records for a parameter its template declares, next
to the value its step instructed. The status is a copy of the procedure's,
kept by the cascade.*/
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        primary_key(
            procedure_namespace_id,
            procedure_id,
            parameter_namespace_id,
            parameter_id,
            organization_namespace_id,
            organization_id
        )
    )]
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
        ///Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        ///Procedure recording the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        ///Namespace of `parameter_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_namespace_id: ::rosetta_uuid::Uuid,
        ///Parameter of the procedure's template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_id: ::rosetta_uuid::Uuid,
        ///Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Template of the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        ///Status of the procedure, kept equal by the cascade.
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        ///Kind of the parameter's value.
        #[infallible]
        value_kind_id: String,
        ///Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///connetto organization owning the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Value of a number parameter, in the parameter's unit.
        number_value: Option<f64>,
        ///Value of a text parameter.
        text_value: Option<String>,
        ///Value of a boolean parameter.
        #[infallible]
        boolean_value: Option<bool>,
        /**Value the run was instructed to use for a number parameter, its
parent's step parameter, else the template default. The recording
device sends it and the server checks it.*/
        instructed_number_value: Option<f64>,
        ///Value the run was instructed to use for a text parameter.
        instructed_text_value: Option<String>,
        ///Value the run was instructed to use for a boolean parameter.
        #[infallible]
        instructed_boolean_value: Option<bool>,
        /**Why the recorded value differs from the instructed one, or why a value
outside a strict range stands.*/
        deviation_reason: Option<String>,
        ///Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::number_value>
    for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if number_value
                .partial_cmp(&f64::NEG_INFINITY)
                .is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_parameter_values::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if number_value
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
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
    for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues {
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
    impl ::diesel_builders::ValidateColumn<
        procedure_parameter_values::instructed_number_value,
    > for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues {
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
    impl ::diesel_builders::ValidateColumn<
        procedure_parameter_values::instructed_text_value,
    > for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues {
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
    for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues {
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
    for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(number_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::number_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::value_kind_id,
                >>::may_get_column_ref(self),
            ) && (*number_value).is_some() != (value_kind_id.as_str() == "number")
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
            if let (Some(text_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::text_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::value_kind_id,
                >>::may_get_column_ref(self),
            ) && text_value.as_deref().is_some() != (value_kind_id.as_str() == "text")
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
            )
                && !((*instructed_number_value).is_none()
                    || (value_kind_id.as_str() == "number"))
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
            )
                && !(instructed_text_value.as_deref().is_none()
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
            )
                && !((*instructed_boolean_value).is_none()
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
    ///The primary key of a row of `procedure_parameter_values`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct ProcedureParameterValueKey {
        ///The `procedure_namespace_id` column of the key.
        pub procedure_namespace_id: ::rosetta_uuid::Uuid,
        ///The `procedure_id` column of the key.
        pub procedure_id: ::rosetta_uuid::Uuid,
        ///The `parameter_namespace_id` column of the key.
        pub parameter_namespace_id: ::rosetta_uuid::Uuid,
        ///The `parameter_id` column of the key.
        pub parameter_id: ::rosetta_uuid::Uuid,
        ///The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        ///The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `procedure_parameter_values` row from one key on its builder.
    pub trait SetProcedureParameterValueKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureParameterValueKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<
                procedure_parameter_values::procedure_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_parameter_values::procedure_id>
            + ::diesel_builders::SetColumn<
                procedure_parameter_values::parameter_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_parameter_values::parameter_id>
            + ::diesel_builders::SetColumn<
                procedure_parameter_values::organization_namespace_id,
            >
            + ::diesel_builders::SetColumn<procedure_parameter_values::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureParameterValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::procedure_namespace_id,
            >::set_column(self, key.procedure_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::procedure_id,
            >::set_column(self, key.procedure_id);
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::parameter_namespace_id,
            >::set_column(self, key.parameter_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::parameter_id,
            >::set_column(self, key.parameter_id);
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    ///Checks and sets the primary key of a `procedure_parameter_values` row from one key on its builder.
    pub trait TrySetProcedureParameterValueKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureParameterValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<
                procedure_parameter_values::procedure_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_parameter_values::procedure_id>
            + ::diesel_builders::TrySetColumn<
                procedure_parameter_values::parameter_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_parameter_values::parameter_id>
            + ::diesel_builders::TrySetColumn<
                procedure_parameter_values::organization_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_parameter_values::organization_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::procedure_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::procedure_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::parameter_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::parameter_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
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
    ) {
        type Output = <(
            procedure_parameter_values::procedure_namespace_id,
            procedure_parameter_values::procedure_id,
            procedure_parameter_values::parameter_namespace_id,
            procedure_parameter_values::parameter_id,
            procedure_parameter_values::organization_namespace_id,
            procedure_parameter_values::organization_id,
        ) as ::diesel::expression_methods::EqAll<
            (
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            ),
        >>::Output;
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
        procedure_parameter_values, ::aps_procedures::procedures
    );
}
pub use procedure_parameter_values_model::*;
pub mod procedure_template_decision_variables_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel
    )]
    ///A named reading of a source step used by a deciding step's expressions.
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
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id,
                ::aps_resources::procedure_templates::organization_namespace_id,
                ::aps_resources::procedure_templates::organization_id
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
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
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
                ::aps_resources::procedure_template_slot_bindings::step_namespace_id,
                ::aps_resources::procedure_template_slot_bindings::step_id,
                ::aps_resources::procedure_template_slot_bindings::parent_template_namespace_id,
                ::aps_resources::procedure_template_slot_bindings::parent_template_id,
                ::aps_resources::procedure_template_slot_bindings::child_slot_namespace_id,
                ::aps_resources::procedure_template_slot_bindings::child_slot_id,
                ::aps_resources::procedure_template_slot_bindings::organization_namespace_id,
                ::aps_resources::procedure_template_slot_bindings::organization_id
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
                ::aps_resources::procedure_template_steps::namespace_id,
                ::aps_resources::procedure_template_steps::id,
                ::aps_resources::procedure_template_steps::parent_template_namespace_id,
                ::aps_resources::procedure_template_steps::parent_template_id,
                ::aps_resources::procedure_template_steps::organization_namespace_id,
                ::aps_resources::procedure_template_steps::organization_id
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
                ::aps_resources::procedure_template_step_alternatives::step_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::step_id,
                ::aps_resources::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::parent_template_id,
                ::aps_resources::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::child_template_id,
                ::aps_resources::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::organization_id,
                ::aps_resources::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::child_template_organization_id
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
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id,
                ::aps_resources::procedure_templates::archived,
                ::aps_resources::procedure_templates::organization_namespace_id,
                ::aps_resources::procedure_templates::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_decision_variables)]
    pub struct ProcedureTemplateDecisionVariable {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Identifier of the variable.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        ///Step whose decisions read the variable.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        ///Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Template both steps belong to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        ///Name the expressions use, unique within the step.
        name: String,
        ///Kind of the source value.
        #[infallible]
        value_kind_id: String,
        ///Namespace of `source_step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_step_namespace_id: ::rosetta_uuid::Uuid,
        ///Step whose run records the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_step_id: ::rosetta_uuid::Uuid,
        ///Namespace of `source_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Alternative of the source step supplying the reading.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_template_id: ::rosetta_uuid::Uuid,
        ///Namespace of `source_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        ///connetto organization owning the row named by `source_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_template_organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `parameter_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_namespace_id: Option<::rosetta_uuid::Uuid>,
        ///Parameter whose recorded value the variable reads.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_id: Option<::rosetta_uuid::Uuid>,
        ///Column of the source alternative's run.
        reading_column_name: Option<String>,
        ///Namespace of `source_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        ///Slot whose bound asset supplies the property.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        source_slot_id: Option<::rosetta_uuid::Uuid>,
        ///Column of the bound asset.
        asset_column_name: Option<String>,
        ///Archive state inherited from this resource.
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
    for <procedure_template_decision_variables::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                static PATTERN: ::std::sync::LazyLock<::regex::Regex> = ::std::sync::LazyLock::new(||
                {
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
    impl ::diesel_builders::ValidateColumn<
        procedure_template_decision_variables::reading_column_name,
    >
    for <procedure_template_decision_variables::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reading_column_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                static PATTERN: ::std::sync::LazyLock<::regex::Regex> = ::std::sync::LazyLock::new(||
                {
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
    impl ::diesel_builders::ValidateColumn<
        procedure_template_decision_variables::asset_column_name,
    >
    for <procedure_template_decision_variables::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(asset_column_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                static PATTERN: ::std::sync::LazyLock<::regex::Regex> = ::std::sync::LazyLock::new(||
                {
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
    for <procedure_template_decision_variables::table as ::diesel_builders::TableExt>::NewValues {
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
            if let (
                Some(parameter_id),
                Some(reading_column_name),
                Some(asset_column_name),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_decision_variables::parameter_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_decision_variables::reading_column_name,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_decision_variables::asset_column_name,
                >>::may_get_column_ref(self),
            )
                && !(((((*parameter_id).is_some()
                    && reading_column_name.as_deref().is_none())
                    && asset_column_name.as_deref().is_none())
                    || (((*parameter_id).is_none()
                        && reading_column_name.as_deref().is_some())
                        && asset_column_name.as_deref().is_none()))
                    || (((*parameter_id).is_none()
                        && reading_column_name.as_deref().is_none())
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
            ProcedureTemplateDecisionVariableKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `procedure_template_slot_bindings` row that foreign key `procedure_template_decision_variables (source_step_namespace_id, source_step_id, parent_template_namespace_id, parent_template_id, source_slot_namespace_id, source_slot_id, organization_namespace_id, organization_id) REFERENCES procedure_template_slot_bindings (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_slot_namespace_id, child_slot_id, organization_namespace_id, organization_id)` references, or `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn procedure_template_slot_binding_key(
            &self,
        ) -> Option<::aps_resources::ProcedureTemplateSlotBindingKey> {
            Some(::aps_resources::ProcedureTemplateSlotBindingKey {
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
    ///The primary key of a row of `procedure_template_decision_variables`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct ProcedureTemplateDecisionVariableKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `procedure_template_decision_variables` row from one key on its builder.
    pub trait SetProcedureTemplateDecisionVariableKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateDecisionVariableKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateDecisionVariableKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateDecisionVariableKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_template_decision_variables::table,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_decision_variables::namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_decision_variables::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateDecisionVariableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_decision_variables::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_decision_variables::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `procedure_template_decision_variables` row from one key on its builder.
    pub trait TrySetProcedureTemplateDecisionVariableKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateDecisionVariableKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
        T: ::diesel::associations::HasTable<
                Table = procedure_template_decision_variables::table,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<procedure_template_decision_variables::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_decision_variables::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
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
    ) {
        type Output = <(
            procedure_template_decision_variables::namespace_id,
            procedure_template_decision_variables::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateDecisionVariableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `source_step_namespace_id, source_step_id, parent_template_namespace_id, parent_template_id, source_slot_namespace_id, source_slot_id, organization_namespace_id, organization_id` columns of a `procedure_template_decision_variables` row from one key on its builder.
    pub trait SetProcedureTemplateDecisionVariableProcedureTemplateSlotBindingKey: Sized {
        ///Sets `source_step_namespace_id`, `source_step_id`, `parent_template_namespace_id`, `parent_template_id`, `source_slot_namespace_id`, `source_slot_id`, `organization_namespace_id`, `organization_id` from `key`.
        fn procedure_template_slot_binding_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateSlotBindingKey,
        ) -> &mut Self;
        ///Sets `source_step_namespace_id`, `source_step_id`, `parent_template_namespace_id`, `parent_template_id`, `source_slot_namespace_id`, `source_slot_id`, `organization_namespace_id`, `organization_id` from `key`.
        #[inline]
        #[must_use]
        fn procedure_template_slot_binding_key(
            mut self,
            key: ::aps_resources::ProcedureTemplateSlotBindingKey,
        ) -> Self {
            self.procedure_template_slot_binding_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateDecisionVariableProcedureTemplateSlotBindingKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_decision_variables::source_step_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_decision_variables::source_step_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_decision_variables::parent_template_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_decision_variables::parent_template_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_decision_variables::source_slot_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_decision_variables::source_slot_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_decision_variables::organization_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_decision_variables::organization_id,
            >,
    {
        #[inline]
        fn procedure_template_slot_binding_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateSlotBindingKey,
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
    ///Checks and sets the `source_step_namespace_id, source_step_id, parent_template_namespace_id, parent_template_id, source_slot_namespace_id, source_slot_id, organization_namespace_id, organization_id` columns of a `procedure_template_decision_variables` row from one key on its builder.
    pub trait TrySetProcedureTemplateDecisionVariableProcedureTemplateSlotBindingKey: Sized {
        ///Checks and sets `source_step_namespace_id`, `source_step_id`, `parent_template_namespace_id`, `parent_template_id`, `source_slot_namespace_id`, `source_slot_id`, `organization_namespace_id`, `organization_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_procedure_template_slot_binding_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateSlotBindingKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `source_step_namespace_id`, `source_step_id`, `parent_template_namespace_id`, `parent_template_id`, `source_slot_namespace_id`, `source_slot_id`, `organization_namespace_id`, `organization_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_procedure_template_slot_binding_key(
            mut self,
            key: ::aps_resources::ProcedureTemplateSlotBindingKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_procedure_template_slot_binding_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateDecisionVariableProcedureTemplateSlotBindingKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::source_step_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::source_step_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::parent_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::parent_template_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::source_slot_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::source_slot_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::organization_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_decision_variables::organization_id,
            >,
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
            key: ::aps_resources::ProcedureTemplateSlotBindingKey,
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
        ::aps_resources::procedure_template_slot_bindings
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables, ::aps_resources::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables,
        ::aps_resources::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables, ::aps_resources::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_decision_variables, ::aps_resources::procedure_templates
    );
}
pub use procedure_template_decision_variables_model::*;
pub mod procedure_template_parameters_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel
    )]
    ///A named procedure value with an optional default in its quantity kind's unit.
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
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id,
                ::aps_resources::procedure_templates::organization_namespace_id,
                ::aps_resources::procedure_templates::organization_id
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
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id,
                ::aps_resources::procedure_templates::archived,
                ::aps_resources::procedure_templates::organization_namespace_id,
                ::aps_resources::procedure_templates::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_parameters)]
    pub struct ProcedureTemplateParameter {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Identifier of the parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///connetto organization owning the template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Template declaring the parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        ///Name, unique within the template.
        name: String,
        ///Free-text description of what the value means.
        description: Option<String>,
        ///Kind of the value, `number`, `text` or `boolean`.
        #[infallible]
        value_kind_id: String,
        ///Quantity kind fixing the canonical unit of a number.
        #[infallible]
        quantity_kind_id: Option<String>,
        ///Whether a procedure completes only with a value recorded.
        #[table_model(database_default)]
        #[infallible]
        required: bool,
        /**Whether a completed procedure still accepts the value, which arrives
after the run, as a laboratory result does.*/
        #[table_model(database_default)]
        #[infallible]
        fillable_after_close: bool,
        ///Default of a number parameter.
        default_number: Option<f64>,
        ///Lowest admissible value before a procedure records a deviation.
        minimum_number: Option<f64>,
        ///Highest admissible value before a procedure records a deviation.
        maximum_number: Option<f64>,
        ///Default of a text parameter.
        default_text: Option<String>,
        ///Default of a boolean parameter.
        #[infallible]
        default_boolean: Option<bool>,
        /**How the range binds a run, `strict` or `guideline`. A value outside a
strict range needs its reason before the run completes, and one outside
a guideline range is a deviation.*/
        #[table_model(database_default)]
        #[infallible]
        range_enforcement_id: String,
        /**Percentage of the instructed value by which a recorded number may
differ from it before the run records a deviation. Without one, any
difference is a deviation.*/
        tolerance_percentage: Option<f64>,
        ///Archive state inherited from this resource.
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
        procedure_template_parameters::namespace_id, procedure_template_parameters::id,
        procedure_template_parameters::procedure_template_namespace_id,
        procedure_template_parameters::procedure_template_id,
        procedure_template_parameters::value_kind_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_parameters::namespace_id, procedure_template_parameters::id,
        procedure_template_parameters::procedure_template_namespace_id,
        procedure_template_parameters::procedure_template_id,
        procedure_template_parameters::value_kind_id,
        procedure_template_parameters::organization_namespace_id,
        procedure_template_parameters::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_parameters::name>
    for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
    for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
    for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
            if default_number
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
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
    for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
            if minimum_number
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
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
    for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
            if maximum_number
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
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
    for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
    impl ::diesel_builders::ValidateColumn<
        procedure_template_parameters::tolerance_percentage,
    >
    for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
    for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
            )
                && quantity_kind_id.as_deref().is_some()
                    != (value_kind_id.as_str() == "number")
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
            if let (
                Some(range_enforcement_id),
                Some(minimum_number),
                Some(maximum_number),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::range_enforcement_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::minimum_number,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_parameters::maximum_number,
                >>::may_get_column_ref(self),
            )
                && !(((range_enforcement_id.as_str() == "guideline")
                    || (*minimum_number).is_some()) || (*maximum_number).is_some())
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
            )
                && !((*tolerance_percentage).is_none()
                    || (value_kind_id.as_str() == "number"))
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
            )
                && !((value_kind_id.as_str() == "number")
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
            )
                && minimum_number
                    .as_ref()
                    .is_some_and(|minimum_number| {
                        maximum_number
                            .as_ref()
                            .is_some_and(|maximum_number| {
                                minimum_number > maximum_number
                            })
                    })
            {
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
                if default_number
                    .as_ref()
                    .is_some_and(|default_number| {
                        minimum_number
                            .as_ref()
                            .is_some_and(|minimum_number| {
                                default_number < minimum_number
                            })
                    })
                {
                    return Err(
                        ::validation_errors::ValidationError::greater_than(
                            <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::procedure_template_parameters::default_number::NAME,
                            crate::procedure_template_parameters::minimum_number::NAME,
                        ),
                    );
                }
                if default_number
                    .as_ref()
                    .is_some_and(|default_number| {
                        maximum_number
                            .as_ref()
                            .is_some_and(|maximum_number| {
                                default_number > maximum_number
                            })
                    })
                {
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
            )
                && !(default_text.as_deref().is_none()
                    || (value_kind_id.as_str() == "text"))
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
            ProcedureTemplateParameterKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    ///The primary key of a row of `procedure_template_parameters`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct ProcedureTemplateParameterKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `procedure_template_parameters` row from one key on its builder.
    pub trait SetProcedureTemplateParameterKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateParameterKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            ::diesel_builders::SetColumn::<
                procedure_template_parameters::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_parameters::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `procedure_template_parameters` row from one key on its builder.
    pub trait TrySetProcedureTemplateParameterKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateParameterKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
            + ::diesel_builders::TrySetColumn<
                procedure_template_parameters::namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_parameters::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_parameters::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_parameters::id,
            >>::Error,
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
            ::diesel_builders::TrySetColumn::<
                procedure_template_parameters::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateParameterKey>
    for (
        procedure_template_parameters::namespace_id,
        procedure_template_parameters::id,
    ) {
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
        procedure_template_parameters, ::aps_resources::procedure_templates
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
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    /**The value a parent template fixes for a parameter of a step alternative's
child template, replacing the child's default in that step.*/
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        primary_key(
            step_namespace_id,
            step_id,
            parent_template_namespace_id,
            parent_template_id,
            parameter_namespace_id,
            parameter_id,
            organization_namespace_id,
            organization_id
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
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id,
                ::aps_resources::procedure_templates::organization_namespace_id,
                ::aps_resources::procedure_templates::organization_id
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
                ::aps_resources::procedure_template_step_alternatives::step_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::step_id,
                ::aps_resources::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::parent_template_id,
                ::aps_resources::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::child_template_id,
                ::aps_resources::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::organization_id,
                ::aps_resources::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_resources::procedure_template_step_alternatives::child_template_organization_id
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
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id,
                ::aps_resources::procedure_templates::archived,
                ::aps_resources::procedure_templates::organization_namespace_id,
                ::aps_resources::procedure_templates::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_step_parameters)]
    pub struct ProcedureTemplateStepParameter {
        ///Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        ///Step whose child parameter is fixed.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        ///Namespace of `parameter_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_namespace_id: ::rosetta_uuid::Uuid,
        ///Parameter of the step's child template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_id: ::rosetta_uuid::Uuid,
        ///Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        ///Namespace of `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        ///Alternative of the step declaring the parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        ///Namespace of `child_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        ///connetto organization owning the row named by `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_id: ::rosetta_uuid::Uuid,
        ///Kind of the parameter's value.
        #[infallible]
        value_kind_id: String,
        ///Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        ///connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        ///Value of a number parameter.
        number_value: Option<f64>,
        ///Value of a text parameter.
        text_value: Option<String>,
        ///Value of a boolean parameter.
        #[infallible]
        boolean_value: Option<bool>,
        ///Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<
        procedure_template_step_parameters::number_value,
    >
    for <procedure_template_step_parameters::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if number_value
                .partial_cmp(&f64::NEG_INFINITY)
                .is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_step_parameters::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if number_value
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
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
    impl ::diesel_builders::ValidateColumn<
        procedure_template_step_parameters::text_value,
    >
    for <procedure_template_step_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
    for <procedure_template_step_parameters::table as ::diesel_builders::TableExt>::NewValues {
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
    ///The primary key of a row of `procedure_template_step_parameters`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct ProcedureTemplateStepParameterKey {
        ///The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        ///The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        ///The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        ///The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        ///The `parameter_namespace_id` column of the key.
        pub parameter_namespace_id: ::rosetta_uuid::Uuid,
        ///The `parameter_id` column of the key.
        pub parameter_id: ::rosetta_uuid::Uuid,
        ///The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        ///The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `procedure_template_step_parameters` row from one key on its builder.
    pub trait SetProcedureTemplateStepParameterKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepParameterKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepParameterKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepParameterKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_template_step_parameters::table,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::step_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_parameters::step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::parent_template_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::parent_template_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::parameter_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::parameter_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::organization_namespace_id,
            >
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::organization_id,
            >,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepParameterKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::step_id,
            >::set_column(self, key.step_id);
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
    ///Checks and sets the primary key of a `procedure_template_step_parameters` row from one key on its builder.
    pub trait TrySetProcedureTemplateStepParameterKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepParameterKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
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
        T: ::diesel::associations::HasTable<
                Table = procedure_template_step_parameters::table,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::step_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::step_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::parent_template_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::parent_template_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::parameter_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::parameter_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::organization_namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::organization_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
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
    ) {
        type Output = <(
            procedure_template_step_parameters::step_namespace_id,
            procedure_template_step_parameters::step_id,
            procedure_template_step_parameters::parent_template_namespace_id,
            procedure_template_step_parameters::parent_template_id,
            procedure_template_step_parameters::parameter_namespace_id,
            procedure_template_step_parameters::parameter_id,
            procedure_template_step_parameters::organization_namespace_id,
            procedure_template_step_parameters::organization_id,
        ) as ::diesel::expression_methods::EqAll<
            (
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            ),
        >>::Output;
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
        ::aps_resources::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters, ::aps_resources::procedure_templates
    );
}
pub use procedure_template_step_parameters_model::*;
pub mod quantity_kinds_model {
    #[derive(Clone, Default, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    ///Canonical units for generic numeric parameters.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = quantity_kinds)]
    pub struct QuantityKind {
        ///Quantity name.
        id: String,
        ///Symbol displayed beside a stored value.
        unit_symbol: String,
        ///UCUM code of the stored unit.
        ucum_code: String,
    }
    impl ::diesel_builders::ValidateColumn<quantity_kinds::id>
    for <quantity_kinds::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::quantity_kinds::id::NAME,
                    ),
                );
            }
            if id.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::quantity_kinds::id::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<quantity_kinds::unit_symbol>
    for <quantity_kinds::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(unit_symbol: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if unit_symbol.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::quantity_kinds::unit_symbol::NAME,
                    ),
                );
            }
            if unit_symbol.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::quantity_kinds::unit_symbol::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<quantity_kinds::ucum_code>
    for <quantity_kinds::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(ucum_code: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if ucum_code.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::quantity_kinds::ucum_code::NAME,
                    ),
                );
            }
            if ucum_code.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::quantity_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::quantity_kinds::ucum_code::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use quantity_kinds_model::*;
pub mod range_enforcements_model {
    #[derive(Clone, Default, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    /**How a number parameter's range binds a run. A value outside a `strict`
range needs its reason before the run completes, and one outside a
`guideline` range is a deviation.*/
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = range_enforcements)]
    pub struct RangeEnforcement {
        ///Enforcement name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<range_enforcements::id>
    for <range_enforcements::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::range_enforcements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::range_enforcements::id::NAME,
                    ),
                );
            }
            if id.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::range_enforcements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::range_enforcements::id::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use range_enforcements_model::*;
pub mod unit_rules_model {
    #[derive(Clone, Default, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    /**Form of the unit rule of a number parameter or a number result of a
catalog function.*/
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = unit_rules)]
    pub struct UnitRule {
        ///Rule name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<unit_rules::id>
    for <unit_rules::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::unit_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::unit_rules::id::NAME,
                    ),
                );
            }
            if id.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::unit_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::unit_rules::id::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use unit_rules_model::*;
pub mod value_declarations_model {
    #[derive(Clone, Debug, PartialOrd, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel
    )]
    ///What a value holds and the limits it keeps, declared by a model property, a template variable or a catalog function parameter.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_resources::TableName, foreign_key = table_name_id))]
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
    #[diesel(belongs_to(aps_resources::SlotRole, foreign_key = role_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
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
    #[table_model(foreign_key((role_id), (::aps_resources::slot_roles::id)))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                resource_namespace_id,
                resource_id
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
            (value_kind_id, storage_id),
            (
                ::aps_procedure_template_parameters::value_kinds::id,
                ::aps_procedure_template_parameters::value_kinds::storage_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (asset_model_namespace_id, asset_model_id),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                typing_declaration_namespace_id,
                typing_declaration_id,
                typing_declaration_value_kind_id,
                typing_declaration_storage_id
            ),
            (
                value_declarations::namespace_id,
                value_declarations::id,
                value_declarations::value_kind_id,
                value_declarations::storage_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                placed_into_declaration_namespace_id,
                placed_into_declaration_id,
                placed_into_declaration_value_kind_id,
                placed_into_declaration_storage_id
            ),
            (
                value_declarations::namespace_id,
                value_declarations::id,
                value_declarations::value_kind_id,
                value_declarations::storage_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_from_declaration_namespace_id,
                retrieved_from_declaration_id,
                retrieved_from_declaration_value_kind_id,
                retrieved_from_declaration_storage_id
            ),
            (
                value_declarations::namespace_id,
                value_declarations::id,
                value_declarations::value_kind_id,
                value_declarations::storage_id
            )
        )
    )]
    #[diesel(table_name = value_declarations)]
    pub struct ValueDeclaration {
        ///Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        ///Identifier of the declaration.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        ///Namespace of `organization_id`, `NULL` exactly where the declaration has no owner.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        ///connetto organization owning the declaration, `NULL` for a catalog function parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: Option<::rosetta_uuid::Uuid>,
        ///Namespace of `resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: Option<::rosetta_uuid::Uuid>,
        ///Resource owning the declaration, `NULL` for a catalog function parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: Option<::rosetta_uuid::Uuid>,
        ///Table holding the row that declares this value.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        ///Kind of the value.
        #[infallible]
        value_kind_id: String,
        ///Storage of `value_kind_id`.
        #[infallible]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        storage_id: ::aps_public_value_storage::ValueStorage,
        ///Whether the value may be absent.
        #[table_model(database_default)]
        #[infallible]
        nullable: bool,
        ///Kind of quantity a number measures.
        #[infallible]
        quantity_kind_id: Option<String>,
        ///UCUM code of the unit a number is held in.
        unit: Option<String>,
        ///Least number admitted, `-Infinity` without a lower bound.
        minimum_float: Option<f64>,
        ///Greatest number admitted, `Infinity` without an upper bound.
        maximum_float: Option<f64>,
        ///Tolerance of a number, as a percentage of the value.
        tolerance_percentage: Option<f64>,
        ///Whether a number or an integer outside its bounds is refused or flagged.
        #[infallible]
        range_enforcement_id: Option<String>,
        ///Number proposed when none is given.
        default_float: Option<f64>,
        ///Least integer admitted.
        #[infallible]
        minimum_integer: Option<i64>,
        ///Greatest integer admitted.
        #[infallible]
        maximum_integer: Option<i64>,
        ///Integer proposed when none is given.
        #[infallible]
        default_integer: Option<i64>,
        ///Boolean proposed when none is given.
        #[infallible]
        default_boolean: Option<bool>,
        ///Greatest number of characters of a text.
        #[infallible]
        maximum_length: Option<i32>,
        ///Text proposed when none is given.
        default_text: Option<String>,
        ///Whether an instant is compared with the clock of the server.
        #[infallible]
        clock_checked: Option<bool>,
        ///Namespace of `asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        ///Model an asset, a model or a collection of assets belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_id: Option<::rosetta_uuid::Uuid>,
        ///Namespace of `typing_declaration_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        typing_declaration_namespace_id: Option<::rosetta_uuid::Uuid>,
        ///Declaration of a model whose value is the model of this asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        typing_declaration_id: Option<::rosetta_uuid::Uuid>,
        ///Kind of `typing_declaration_id`, `asset_model` where it is named.
        #[table_model(generated)]
        typing_declaration_value_kind_id: Option<String>,
        ///Storage of `typing_declaration_id`, `asset_model` where it is named.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        typing_declaration_storage_id: Option<::aps_public_value_storage::ValueStorage>,
        ///Role an asset or a collection of assets plays in its step.
        #[infallible]
        role_id: Option<String>,
        ///Whether an asset must be named.
        #[infallible]
        requires_asset: Option<bool>,
        ///Namespace of `placed_into_declaration_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_declaration_namespace_id: Option<::rosetta_uuid::Uuid>,
        ///Declaration of the asset this asset is placed into.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_declaration_id: Option<::rosetta_uuid::Uuid>,
        ///Kind of `placed_into_declaration_id`, `asset` where it is named.
        #[table_model(generated)]
        placed_into_declaration_value_kind_id: Option<String>,
        ///Storage of `placed_into_declaration_id`, `asset` where it is named.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        placed_into_declaration_storage_id: Option<
            ::aps_public_value_storage::ValueStorage,
        >,
        ///Namespace of `retrieved_from_declaration_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_declaration_namespace_id: Option<::rosetta_uuid::Uuid>,
        ///Declaration of the asset this asset is retrieved from.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_declaration_id: Option<::rosetta_uuid::Uuid>,
        ///Kind of `retrieved_from_declaration_id`, `asset` where it is named.
        #[table_model(generated)]
        retrieved_from_declaration_value_kind_id: Option<String>,
        ///Storage of `retrieved_from_declaration_id`, `asset` where it is named.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        retrieved_from_declaration_storage_id: Option<
            ::aps_public_value_storage::ValueStorage,
        >,
        ///Fewest assets a collection holds.
        #[infallible]
        minimum_count: Option<i32>,
        ///Most assets a collection holds.
        #[infallible]
        maximum_count: Option<i32>,
        ///Whether a collection with fewer assets than `minimum_count` fails its step.
        #[infallible]
        shortfall_fails: Option<bool>,
    }
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id, value_declarations::id,
        value_declarations::table_name_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id, value_declarations::id,
        value_declarations::value_kind_id, value_declarations::storage_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id, value_declarations::id,
        value_declarations::resource_namespace_id, value_declarations::resource_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id, value_declarations::id,
        value_declarations::value_kind_id, value_declarations::storage_id,
        value_declarations::resource_namespace_id, value_declarations::resource_id
    );
    impl ::diesel_builders::ValidateColumn<value_declarations::unit>
    for <value_declarations::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(unit: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if unit.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::value_declarations::unit::NAME,
                    ),
                );
            }
            if unit.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::value_declarations::unit::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<value_declarations::minimum_float>
    for <value_declarations::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(minimum_float: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if minimum_float
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::value_declarations::minimum_float::NAME],
                        "minimum_float < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<value_declarations::maximum_float>
    for <value_declarations::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(maximum_float: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if maximum_float
                .partial_cmp(&f64::NEG_INFINITY)
                .is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::value_declarations::maximum_float::NAME],
                        "maximum_float > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if maximum_float
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_gt)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::value_declarations::maximum_float::NAME],
                        "maximum_float <= 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<value_declarations::tolerance_percentage>
    for <value_declarations::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if tolerance_percentage <= &0f64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::value_declarations::tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if tolerance_percentage > &100f64 {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::value_declarations::tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<value_declarations::default_float>
    for <value_declarations::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(default_float: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if default_float
                .partial_cmp(&f64::NEG_INFINITY)
                .is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::value_declarations::default_float::NAME],
                        "default_float > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if default_float
                .partial_cmp(&f64::INFINITY)
                .is_none_or(::core::cmp::Ordering::is_ge)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::value_declarations::default_float::NAME],
                        "default_float < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<value_declarations::default_text>
    for <value_declarations::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(default_text: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if default_text.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::value_declarations::default_text::NAME,
                    ),
                );
            }
            if default_text.chars().count() > 65536usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::value_declarations::default_text::NAME,
                        65536usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<value_declarations::table>
    for <value_declarations::table as ::diesel_builders::TableExt>::NewValues {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(organization_namespace_id),
                Some(organization_id),
                Some(resource_namespace_id),
                Some(resource_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::organization_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::organization_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::resource_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::resource_id,
                >>::may_get_column_ref(self),
            ) {
                if (*organization_namespace_id).is_none() != (*organization_id).is_none()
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
                if (*organization_id).is_none() != (*resource_namespace_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::value_declarations::organization_id::NAME,
                                crate::value_declarations::resource_namespace_id::NAME,
                            ],
                            "(organization_id IS NULL) = (resource_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*resource_namespace_id).is_none() != (*resource_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::value_declarations::resource_namespace_id::NAME,
                                crate::value_declarations::resource_id::NAME,
                            ],
                            "(resource_namespace_id IS NULL) = (resource_id IS NULL)",
                        ),
                    );
                }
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
            if let (
                Some(typing_declaration_namespace_id),
                Some(typing_declaration_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::typing_declaration_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::typing_declaration_id,
                >>::may_get_column_ref(self),
            )
                && (*typing_declaration_namespace_id).is_none()
                    != (*typing_declaration_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::typing_declaration_namespace_id::NAME,
                            crate::value_declarations::typing_declaration_id::NAME,
                        ],
                        "(typing_declaration_namespace_id IS NULL) = (typing_declaration_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(placed_into_declaration_namespace_id),
                Some(placed_into_declaration_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::placed_into_declaration_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::placed_into_declaration_id,
                >>::may_get_column_ref(self),
            )
                && (*placed_into_declaration_namespace_id).is_none()
                    != (*placed_into_declaration_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::placed_into_declaration_namespace_id::NAME,
                            crate::value_declarations::placed_into_declaration_id::NAME,
                        ],
                        "(placed_into_declaration_namespace_id IS NULL) = (placed_into_declaration_id IS NULL)",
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
            )
                && (*retrieved_from_declaration_namespace_id).is_none()
                    != (*retrieved_from_declaration_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::retrieved_from_declaration_namespace_id::NAME,
                            crate::value_declarations::retrieved_from_declaration_id::NAME,
                        ],
                        "(retrieved_from_declaration_namespace_id IS NULL) = (retrieved_from_declaration_id IS NULL)",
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
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        ///Returns the key of the `asset_models` row that foreign key `value_declarations (asset_model_namespace_id, asset_model_id) REFERENCES asset_models (namespace_id, id)` references, or `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn asset_model_key(&self) -> Option<::aps_resources::AssetModelKey> {
            Some(::aps_resources::AssetModelKey {
                namespace_id: self.asset_model_namespace_id?,
                id: self.asset_model_id?,
            })
        }
    }
    ///The primary key of a row of `value_declarations`.
    #[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    pub struct ValueDeclarationKey {
        ///The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        ///The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    ///Sets the primary key of a `value_declarations` row from one key on its builder.
    pub trait SetValueDeclarationKey: Sized {
        ///Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ValueDeclarationKey) -> &mut Self;
        ///Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<value_declarations::namespace_id>
            + ::diesel_builders::SetColumn<value_declarations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ValueDeclarationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the primary key of a `value_declarations` row from one key on its builder.
    pub trait TrySetValueDeclarationKey: Sized {
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_key_ref(
            &mut self,
            key: ValueDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets every column of the primary key from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_key(
            mut self,
            key: ValueDeclarationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetValueDeclarationKey for T
    where
        T: ::diesel::associations::HasTable<Table = value_declarations::table>
            + ::diesel_builders::TrySetColumn<value_declarations::namespace_id>
            + ::diesel_builders::TrySetColumn<value_declarations::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                value_declarations::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<value_declarations::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ValueDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                value_declarations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                value_declarations::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ValueDeclarationKey>
    for (value_declarations::namespace_id, value_declarations::id) {
        type Output = <(
            value_declarations::namespace_id,
            value_declarations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ValueDeclarationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ///Sets the `asset_model_namespace_id, asset_model_id` columns of a `value_declarations` row from one key on its builder.
    pub trait SetValueDeclarationAssetModelKey: Sized {
        ///Sets `asset_model_namespace_id`, `asset_model_id` from `key`.
        fn asset_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> &mut Self;
        ///Sets `asset_model_namespace_id`, `asset_model_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_model_key(mut self, key: ::aps_resources::AssetModelKey) -> Self {
            self.asset_model_key_ref(key);
            self
        }
    }
    impl<T> SetValueDeclarationAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<value_declarations::asset_model_namespace_id>
            + ::diesel_builders::SetColumn<value_declarations::asset_model_id>,
    {
        #[inline]
        fn asset_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                value_declarations::asset_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                value_declarations::asset_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    ///Checks and sets the `asset_model_namespace_id, asset_model_id` columns of a `value_declarations` row from one key on its builder.
    pub trait TrySetValueDeclarationAssetModelKey: Sized {
        ///Checks and sets `asset_model_namespace_id`, `asset_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        fn try_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        ///Checks and sets `asset_model_namespace_id`, `asset_model_id` from `key`.
        ///
        ///# Errors
        ///
        ///Returns a validation error if a column or a propagated value is rejected.
        #[inline]
        fn try_asset_model_key(
            mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_asset_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetValueDeclarationAssetModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<value_declarations::asset_model_namespace_id>
            + ::diesel_builders::TrySetColumn<value_declarations::asset_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                value_declarations::asset_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                value_declarations::asset_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                value_declarations::asset_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                value_declarations::asset_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations, ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations, ::aps_procedure_template_parameters::quantity_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations, ::aps_procedure_template_parameters::range_enforcements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations, ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations, ::aps_resources::slot_roles
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations, ::aps_resources::table_names
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations, ::aps_procedure_template_parameters::value_kinds
    );
}
pub use value_declarations_model::*;
pub mod value_kinds_model {
    #[derive(Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq)]
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel
    )]
    /**Kind of a declared value, over the storage that holds its payload. A kind
over an existing storage is a row.*/
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = value_kinds)]
    pub struct ValueKind {
        ///Kind name.
        id: String,
        ///Storage of the payload.
        #[infallible]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        storage_id: ::aps_public_value_storage::ValueStorage,
    }
    ::diesel_builders::prelude::unique_index!(value_kinds::id, value_kinds::storage_id);
    impl ::diesel_builders::ValidateColumn<value_kinds::id>
    for <value_kinds::table as ::diesel_builders::TableExt>::NewValues {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::value_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::value_kinds::id::NAME,
                    ),
                );
            }
            if id.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::value_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::value_kinds::id::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use value_kinds_model::*;
