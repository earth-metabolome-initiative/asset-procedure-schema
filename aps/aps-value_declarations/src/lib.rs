#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_value_declarations;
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
    #[table_model(ancestors(aps_value_declarations::value_declarations))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(
            aps_value_declarations::CatalogFunction,
            foreign_key = catalog_function_id
        )
    )]
    #[diesel(belongs_to(aps_value_declarations::UnitRule, foreign_key = unit_rule_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (catalog_function_id),
            (::aps_value_declarations::catalog_functions::id)
        )
    )]
    #[table_model(
        foreign_key((unit_rule_id), (::aps_value_declarations::unit_rules::id))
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
    #[table_model(default(
        aps_value_declarations::value_declarations::table_name_id,
        ::aps_public_table_kind::TableKind::CatalogFunctionParameters
    ))]
    #[diesel(table_name = catalog_function_parameters)]
    pub struct CatalogFunctionParameter {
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
        /// How the unit of the argument is judged.
        #[infallible]
        unit_rule_id: String,
        /// Position of the parameter whose unit this parameter follows.
        #[infallible]
        unit_position: Option<i32>,
        /// Whether the argument must be on a ratio scale.
        #[table_model(database_default)]
        #[infallible]
        ratio_scale: bool,
    }
    ::diesel_builders::prelude::unique_index!(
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
    impl ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::namespace_id>
        for CatalogFunctionParameter
    {
        fn get_column_ref(
            &self,
        ) -> &<catalog_function_parameters::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::id>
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
            CatalogFunctionParameterKey { namespace_id: self.namespace_id, id: self.id }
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
            + ::diesel_builders::SetColumn<catalog_function_parameters::namespace_id>
            + ::diesel_builders::SetColumn<catalog_function_parameters::id>
            + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::namespace_id>
            + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: CatalogFunctionParameterKey) -> &mut Self {
            ::diesel_builders::SetColumn::<catalog_function_parameters::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<catalog_function_parameters::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `catalog_function_parameters` row
    /// from one key on its builder.
    pub trait TrySetCatalogFunctionParameterKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: CatalogFunctionParameterKey,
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
                ::aps_value_declarations::value_declarations::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_value_declarations::value_declarations::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    catalog_function_parameters::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<catalog_function_parameters::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_value_declarations::value_declarations::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_value_declarations::value_declarations::id,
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
            ::diesel_builders::TrySetColumn::<catalog_function_parameters::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_value_declarations::value_declarations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_value_declarations::value_declarations::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CatalogFunctionParameterKey> for ::aps_value_declarations::ValueDeclarationKey {
        #[inline]
        fn from(key: CatalogFunctionParameterKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<CatalogFunctionParameterKey>
        for (catalog_function_parameters::namespace_id, catalog_function_parameters::id)
    {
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
        ::aps_value_declarations::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_function_parameters,
        ::aps_value_declarations::unit_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_function_parameters,
        ::aps_value_declarations::value_declarations
    );
}
pub use catalog_function_parameters_model::*;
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Function that templates and models call, written with its rows by the
    /// migration that adds it.
    #[table_model(error = ::validation_errors::ValidationError)]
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
    }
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
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::value_kind_id,
                ::aps_value_declarations::value_declarations::storage_id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
            )
        )
    )]
    #[diesel(table_name = declaration_choices)]
    pub struct DeclarationChoice {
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
        /// Namespace of `resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the declaration.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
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
        declaration_choices::declaration_namespace_id,
        declaration_choices::declaration_id,
        declaration_choices::choice
    );
    ::diesel_builders::prelude::unique_index!(
        declaration_choices::declaration_namespace_id,
        declaration_choices::declaration_id,
        declaration_choices::position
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
            DeclarationChoiceKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `resources` row that foreign key
        /// `declaration_choices (resource_namespace_id, resource_id) REFERENCES
        /// resources (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn resource_key(&self) -> ::aps_resources::ResourceKey {
            ::aps_resources::ResourceKey {
                namespace_id: self.resource_namespace_id,
                id: self.resource_id,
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
            + ::diesel_builders::SetColumn<declaration_choices::namespace_id>
            + ::diesel_builders::SetColumn<declaration_choices::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DeclarationChoiceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<declaration_choices::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<declaration_choices::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `declaration_choices` row from one
    /// key on its builder.
    pub trait TrySetDeclarationChoiceKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: DeclarationChoiceKey,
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
            <T as ::diesel_builders::ValidateColumn<declaration_choices::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<declaration_choices::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: DeclarationChoiceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<declaration_choices::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<declaration_choices::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<DeclarationChoiceKey>
        for (declaration_choices::namespace_id, declaration_choices::id)
    {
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
    /// Sets the `resource_namespace_id, resource_id` columns of a
    /// `declaration_choices` row from one key on its builder.
    pub trait SetDeclarationChoiceResourceKey: Sized {
        /// Sets `resource_namespace_id`, `resource_id` from `key`.
        fn resource_key_ref(&mut self, key: ::aps_resources::ResourceKey) -> &mut Self;
        /// Sets `resource_namespace_id`, `resource_id` from `key`.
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
            ::diesel_builders::SetColumn::<declaration_choices::resource_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<declaration_choices::resource_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `resource_namespace_id, resource_id` columns of a
    /// `declaration_choices` row from one key on its builder.
    pub trait TrySetDeclarationChoiceResourceKey: Sized {
        /// Checks and sets `resource_namespace_id`, `resource_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_resource_key_ref(
            &mut self,
            key: ::aps_resources::ResourceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `resource_namespace_id`, `resource_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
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
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    declaration_choices::resource_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<declaration_choices::resource_id>>::Error>,
    {
        #[inline]
        fn try_resource_key_ref(
            &mut self,
            key: ::aps_resources::ResourceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                declaration_choices::resource_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<declaration_choices::resource_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        declaration_choices,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        declaration_choices,
        ::aps_value_declarations::value_declarations
    );
}
pub use declaration_choices_model::*;
pub mod model_property_declarations_model {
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
    /// A property a model declares for itself or for its assets.
    #[table_model(ancestors(aps_value_declarations::value_declarations))]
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
    #[table_model(default(
        aps_value_declarations::value_declarations::table_name_id,
        ::aps_public_table_kind::TableKind::ModelPropertyDeclarations
    ))]
    #[diesel(table_name = model_property_declarations)]
    pub struct ModelPropertyDeclaration {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the declaration this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `model_property_declarations`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `model_id`.
        #[same_as(aps_value_declarations::value_declarations::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model declaring the property, which owns the declaration.
        #[same_as(aps_value_declarations::value_declarations::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_id: ::rosetta_uuid::Uuid,
        /// Name of the property.
        name: String,
        /// What the property describes.
        description: Option<String>,
        /// Whether each asset of the model holds its own value.
        #[table_model(database_default)]
        #[infallible]
        applies_to_assets: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        model_property_declarations::model_namespace_id,
        model_property_declarations::model_id,
        model_property_declarations::name
    );
    impl ::diesel_builders::ValidateColumn<model_property_declarations::name>
        for <model_property_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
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
        for <model_property_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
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
    impl ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::namespace_id>
        for ModelPropertyDeclaration
    {
        fn get_column_ref(
            &self,
        ) -> &<model_property_declarations::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::id>
        for ModelPropertyDeclaration
    {
        fn get_column_ref(
            &self,
        ) -> &<model_property_declarations::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ModelPropertyDeclaration {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ModelPropertyDeclarationKey {
            ModelPropertyDeclarationKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `model_property_declarations (model_namespace_id, model_id)
        /// REFERENCES asset_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn model_key(&self) -> ::aps_resources::AssetModelKey {
            ::aps_resources::AssetModelKey {
                namespace_id: self.model_namespace_id,
                id: self.model_id,
            }
        }
    }
    /// The primary key of a row of `model_property_declarations`.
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
    pub struct ModelPropertyDeclarationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `model_property_declarations` row from one key
    /// on its builder.
    pub trait SetModelPropertyDeclarationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ModelPropertyDeclarationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::namespace_id>
            + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ModelPropertyDeclarationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<model_property_declarations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<model_property_declarations::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `model_property_declarations` row
    /// from one key on its builder.
    pub trait TrySetModelPropertyDeclarationKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ModelPropertyDeclarationKey,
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
                ::aps_value_declarations::value_declarations::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_value_declarations::value_declarations::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    model_property_declarations::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<model_property_declarations::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_value_declarations::value_declarations::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_value_declarations::value_declarations::id,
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
            ::diesel_builders::TrySetColumn::<model_property_declarations::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_value_declarations::value_declarations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_value_declarations::value_declarations::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<ModelPropertyDeclarationKey> for ::aps_value_declarations::ValueDeclarationKey {
        #[inline]
        fn from(key: ModelPropertyDeclarationKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ModelPropertyDeclarationKey>
        for (model_property_declarations::namespace_id, model_property_declarations::id)
    {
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
    /// Sets the `model_namespace_id, model_id` columns of a
    /// `model_property_declarations` row from one key on its builder.
    pub trait SetModelPropertyDeclarationModelKey: Sized {
        /// Sets `model_namespace_id`, `model_id` from `key`.
        fn model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self;
        /// Sets `model_namespace_id`, `model_id` from `key`.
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
            ::diesel_builders::SetColumn::<model_property_declarations::model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `model_namespace_id, model_id` columns of a
    /// `model_property_declarations` row from one key on its builder.
    pub trait TrySetModelPropertyDeclarationModelKey: Sized {
        /// Checks and sets `model_namespace_id`, `model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `model_namespace_id`, `model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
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
        T: ::diesel_builders::TrySetColumn<model_property_declarations::model_namespace_id>
            + ::diesel_builders::TrySetColumn<model_property_declarations::model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                model_property_declarations::model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<model_property_declarations::model_id>>::Error,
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
        model_property_declarations,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_declarations,
        ::aps_value_declarations::value_declarations
    );
}
pub use model_property_declarations_model::*;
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
    #[diesel(primary_key(namespace_id, id))]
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
                ::aps_value_declarations::procedure_template_constraints::namespace_id,
                ::aps_value_declarations::procedure_template_constraints::id,
                ::aps_value_declarations::procedure_template_constraints::procedure_template_namespace_id,
                ::aps_value_declarations::procedure_template_constraints::procedure_template_id,
                ::aps_value_declarations::procedure_template_constraints::organization_namespace_id,
                ::aps_value_declarations::procedure_template_constraints::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                variable_namespace_id,
                variable_id,
                procedure_template_namespace_id,
                procedure_template_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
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
        /// Namespace of `variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable passed as the argument, absent for a fixed value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_constraint_arguments::constraint_namespace_id,
        procedure_template_constraint_arguments::constraint_id,
        procedure_template_constraint_arguments::position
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
            Ok(())
        }
    }
    impl ProcedureTemplateConstraintArgument {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateConstraintArgumentKey {
            ProcedureTemplateConstraintArgumentKey { namespace_id: self.namespace_id, id: self.id }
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
            + ::diesel_builders::SetColumn<procedure_template_constraint_arguments::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_constraint_arguments::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateConstraintArgumentKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_constraint_arguments::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_constraint_arguments::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_constraint_arguments` row from one key on its
    /// builder.
    pub trait TrySetProcedureTemplateConstraintArgumentKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateConstraintArgumentKey,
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
            key: ProcedureTemplateConstraintArgumentKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateConstraintArgumentKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_constraint_arguments::table>
            + ::diesel_builders::TrySetColumn<procedure_template_constraint_arguments::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_constraint_arguments::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_constraint_arguments::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_constraint_arguments::id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateConstraintArgumentKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_constraint_arguments::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_constraint_arguments::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateConstraintArgumentKey>
        for (
            procedure_template_constraint_arguments::namespace_id,
            procedure_template_constraint_arguments::id,
        )
    {
        type Output =
            <(
                procedure_template_constraint_arguments::namespace_id,
                procedure_template_constraint_arguments::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateConstraintArgumentKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_arguments,
        ::aps_value_declarations::procedure_template_constraints
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_arguments,
        ::aps_value_declarations::value_declarations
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
            aps_value_declarations::CatalogFunction,
            foreign_key = catalog_function_id
        )
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (catalog_function_id),
            (::aps_value_declarations::catalog_functions::id)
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
    impl ProcedureTemplateConstraint {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateConstraintKey {
            ProcedureTemplateConstraintKey { namespace_id: self.namespace_id, id: self.id }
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
            + ::diesel_builders::SetColumn<procedure_template_constraints::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_constraints::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateConstraintKey) -> &mut Self {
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
        for (procedure_template_constraints::namespace_id, procedure_template_constraints::id)
    {
        type Output = <(
            procedure_template_constraints::namespace_id,
            procedure_template_constraints::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateConstraintKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraints,
        ::aps_value_declarations::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraints,
        ::aps_resources::procedure_templates
    );
}
pub use procedure_template_constraints_model::*;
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
                derived_variable_namespace_id,
                derived_variable_id,
                resource_namespace_id,
                resource_id
            ),
            (
                ::aps_value_declarations::procedure_template_derived_variables::variable_namespace_id,
                ::aps_value_declarations::procedure_template_derived_variables::variable_id,
                ::aps_value_declarations::procedure_template_derived_variables::resource_namespace_id,
                ::aps_value_declarations::procedure_template_derived_variables::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                argument_variable_namespace_id,
                argument_variable_id,
                resource_namespace_id,
                resource_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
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
        procedure_template_derived_arguments::position
    );
    impl ProcedureTemplateDerivedArgument {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateDerivedArgumentKey {
            ProcedureTemplateDerivedArgumentKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `resources` row that foreign key
        /// `procedure_template_derived_arguments (resource_namespace_id,
        /// resource_id) REFERENCES resources (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn resource_key(&self) -> ::aps_resources::ResourceKey {
            ::aps_resources::ResourceKey {
                namespace_id: self.resource_namespace_id,
                id: self.resource_id,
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
            + ::diesel_builders::SetColumn<procedure_template_derived_arguments::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_derived_arguments::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateDerivedArgumentKey) -> &mut Self {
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
            procedure_template_derived_arguments::namespace_id,
            procedure_template_derived_arguments::id,
        )
    {
        type Output =
            <(
                procedure_template_derived_arguments::namespace_id,
                procedure_template_derived_arguments::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateDerivedArgumentKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `resource_namespace_id, resource_id` columns of a
    /// `procedure_template_derived_arguments` row from one key on its builder.
    pub trait SetProcedureTemplateDerivedArgumentResourceKey: Sized {
        /// Sets `resource_namespace_id`, `resource_id` from `key`.
        fn resource_key_ref(&mut self, key: ::aps_resources::ResourceKey) -> &mut Self;
        /// Sets `resource_namespace_id`, `resource_id` from `key`.
        #[inline]
        #[must_use]
        fn resource_key(mut self, key: ::aps_resources::ResourceKey) -> Self {
            self.resource_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateDerivedArgumentResourceKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_derived_arguments::resource_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_derived_arguments::resource_id>,
    {
        #[inline]
        fn resource_key_ref(&mut self, key: ::aps_resources::ResourceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_derived_arguments::resource_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_arguments::resource_id,
            >::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_arguments,
        ::aps_value_declarations::procedure_template_derived_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_arguments,
        ::aps_resources::resources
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// A variable whose value a catalog function computes from other variables
    /// of its template.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(
            aps_value_declarations::CatalogFunction,
            foreign_key = catalog_function_id
        )
    )]
    #[diesel(primary_key(variable_namespace_id, variable_id))]
    #[table_model(
        foreign_key(
            (catalog_function_id),
            (::aps_value_declarations::catalog_functions::id)
        )
    )]
    #[table_model(
        foreign_key(
            (resource_namespace_id, resource_id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(
        foreign_key(
            (variable_namespace_id, variable_id, resource_namespace_id, resource_id),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                instructs_variable_namespace_id,
                instructs_variable_id,
                resource_namespace_id,
                resource_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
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
        /// Function computing the value.
        #[infallible]
        catalog_function_id: String,
        /// Namespace of `instructs_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        instructs_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Input of the template whose instructed value the computed value is.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        instructs_variable_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_derived_variables::instructs_variable_namespace_id,
        procedure_template_derived_variables::instructs_variable_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_derived_variables::variable_namespace_id,
        procedure_template_derived_variables::variable_id,
        procedure_template_derived_variables::resource_namespace_id,
        procedure_template_derived_variables::resource_id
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
                variable_namespace_id: self.variable_namespace_id,
                variable_id: self.variable_id,
            }
        }
        /// Returns the key of the `resources` row that foreign key
        /// `procedure_template_derived_variables (resource_namespace_id,
        /// resource_id) REFERENCES resources (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn resource_key(&self) -> ::aps_resources::ResourceKey {
            ::aps_resources::ResourceKey {
                namespace_id: self.resource_namespace_id,
                id: self.resource_id,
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
                procedure_template_derived_variables::variable_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_derived_variables::variable_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateDerivedVariableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::variable_namespace_id,
            >::set_column(self, key.variable_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::variable_id,
            >::set_column(self, key.variable_id);
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_derived_variables` row from one key on its builder.
    pub trait TrySetProcedureTemplateDerivedVariableKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateDerivedVariableKey,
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
            key: ProcedureTemplateDerivedVariableKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateDerivedVariableKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_derived_variables::table>
            + ::diesel_builders::TrySetColumn<
                procedure_template_derived_variables::variable_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_derived_variables::variable_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_derived_variables::variable_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_derived_variables::variable_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateDerivedVariableKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_derived_variables::variable_namespace_id,
            >::try_set_column(self, key.variable_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_derived_variables::variable_id,
            >::try_set_column(self, key.variable_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateDerivedVariableKey>
        for (
            procedure_template_derived_variables::variable_namespace_id,
            procedure_template_derived_variables::variable_id,
        )
    {
        type Output =
            <(
                procedure_template_derived_variables::variable_namespace_id,
                procedure_template_derived_variables::variable_id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateDerivedVariableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.variable_namespace_id, key.variable_id),
            )
        }
    }
    /// Sets the `resource_namespace_id, resource_id` columns of a
    /// `procedure_template_derived_variables` row from one key on its builder.
    pub trait SetProcedureTemplateDerivedVariableResourceKey: Sized {
        /// Sets `resource_namespace_id`, `resource_id` from `key`.
        fn resource_key_ref(&mut self, key: ::aps_resources::ResourceKey) -> &mut Self;
        /// Sets `resource_namespace_id`, `resource_id` from `key`.
        #[inline]
        #[must_use]
        fn resource_key(mut self, key: ::aps_resources::ResourceKey) -> Self {
            self.resource_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateDerivedVariableResourceKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_derived_variables::resource_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_derived_variables::resource_id>,
    {
        #[inline]
        fn resource_key_ref(&mut self, key: ::aps_resources::ResourceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::resource_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::resource_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `resource_namespace_id, resource_id` columns of a
    /// `procedure_template_derived_variables` row from one key on its builder.
    pub trait TrySetProcedureTemplateDerivedVariableResourceKey: Sized {
        /// Checks and sets `resource_namespace_id`, `resource_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_resource_key_ref(
            &mut self,
            key: ::aps_resources::ResourceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `resource_namespace_id`, `resource_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_resource_key(
            mut self,
            key: ::aps_resources::ResourceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_resource_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateDerivedVariableResourceKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                procedure_template_derived_variables::resource_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_derived_variables::resource_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_derived_variables::resource_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_derived_variables::resource_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_resource_key_ref(
            &mut self,
            key: ::aps_resources::ResourceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_derived_variables::resource_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_derived_variables::resource_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_value_declarations::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_template_derived_variables_model::*;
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
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                condition_namespace_id,
                condition_id,
                procedure_template_namespace_id,
                procedure_template_id,
                required_template_namespace_id,
                required_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::procedure_template_origin_conditions::namespace_id,
                ::aps_value_declarations::procedure_template_origin_conditions::id,
                ::aps_value_declarations::procedure_template_origin_conditions::procedure_template_namespace_id,
                ::aps_value_declarations::procedure_template_origin_conditions::procedure_template_id,
                ::aps_value_declarations::procedure_template_origin_conditions::required_template_namespace_id,
                ::aps_value_declarations::procedure_template_origin_conditions::required_template_id,
                ::aps_value_declarations::procedure_template_origin_conditions::organization_namespace_id,
                ::aps_value_declarations::procedure_template_origin_conditions::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                origin_variable_namespace_id,
                origin_variable_id,
                required_template_namespace_id,
                required_template_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                requiring_variable_namespace_id,
                requiring_variable_id,
                procedure_template_namespace_id,
                procedure_template_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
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
        /// Namespace of `required_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the required variable.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_id: ::rosetta_uuid::Uuid,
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
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_origin_condition_arguments::condition_namespace_id,
        procedure_template_origin_condition_arguments::condition_id,
        procedure_template_origin_condition_arguments::position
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
            Ok(())
        }
    }
    impl ProcedureTemplateOriginConditionArgument {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateOriginConditionArgumentKey {
            ProcedureTemplateOriginConditionArgumentKey {
                namespace_id: self.namespace_id,
                id: self.id,
            }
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
                procedure_template_origin_condition_arguments::namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_origin_condition_arguments::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionArgumentKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_arguments::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_origin_condition_arguments::id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_origin_condition_arguments` row from one key on its
    /// builder.
    pub trait TrySetProcedureTemplateOriginConditionArgumentKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateOriginConditionArgumentKey,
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
            key: ProcedureTemplateOriginConditionArgumentKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateOriginConditionArgumentKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_template_origin_condition_arguments::table,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_condition_arguments::namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_origin_condition_arguments::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_arguments::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_arguments::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateOriginConditionArgumentKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_arguments::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_arguments::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateOriginConditionArgumentKey>
        for (
            procedure_template_origin_condition_arguments::namespace_id,
            procedure_template_origin_condition_arguments::id,
        )
    {
        type Output =
            <(
                procedure_template_origin_condition_arguments::namespace_id,
                procedure_template_origin_condition_arguments::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateOriginConditionArgumentKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_value_declarations::procedure_template_origin_conditions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_template_origin_condition_arguments_model::*;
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
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (catalog_function_id),
            (::aps_value_declarations::catalog_functions::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                requirement_namespace_id,
                requirement_id,
                procedure_template_namespace_id,
                procedure_template_id,
                required_template_namespace_id,
                required_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::procedure_template_origin_requirements::namespace_id,
                ::aps_value_declarations::procedure_template_origin_requirements::id,
                ::aps_value_declarations::procedure_template_origin_requirements::procedure_template_namespace_id,
                ::aps_value_declarations::procedure_template_origin_requirements::procedure_template_id,
                ::aps_value_declarations::procedure_template_origin_requirements::required_template_namespace_id,
                ::aps_value_declarations::procedure_template_origin_requirements::required_template_id,
                ::aps_value_declarations::procedure_template_origin_requirements::organization_namespace_id,
                ::aps_value_declarations::procedure_template_origin_requirements::organization_id
            )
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
        /// Namespace of `required_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the required variable.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_id: ::rosetta_uuid::Uuid,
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
        procedure_template_origin_conditions::organization_namespace_id,
        procedure_template_origin_conditions::organization_id
    );
    impl ProcedureTemplateOriginCondition {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateOriginConditionKey {
            ProcedureTemplateOriginConditionKey { namespace_id: self.namespace_id, id: self.id }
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
            + ::diesel_builders::SetColumn<procedure_template_origin_conditions::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_origin_conditions::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateOriginConditionKey) -> &mut Self {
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
            procedure_template_origin_conditions::namespace_id,
            procedure_template_origin_conditions::id,
        )
    {
        type Output =
            <(
                procedure_template_origin_conditions::namespace_id,
                procedure_template_origin_conditions::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateOriginConditionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_conditions,
        ::aps_value_declarations::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_conditions,
        ::aps_value_declarations::procedure_template_origin_requirements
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
        belongs_to(aps_value_declarations::OriginPresence, foreign_key = presence_id)
    )]
    #[diesel(
        belongs_to(
            aps_value_declarations::RangeEnforcement,
            foreign_key = range_enforcement_id
        )
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key((presence_id), (::aps_value_declarations::origin_presences::id))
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
                input_variable_namespace_id,
                input_variable_id,
                procedure_template_namespace_id,
                procedure_template_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                required_variable_namespace_id,
                required_variable_id,
                required_template_namespace_id,
                required_template_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                hidden_variable_namespace_id,
                hidden_variable_id,
                required_template_namespace_id,
                required_template_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
            )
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
        /// Namespace of `input_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        input_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Input the requirement constrains.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        input_variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `required_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the required variable, standing for every version
        /// sharing its first version.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        required_template_id: ::rosetta_uuid::Uuid,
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
        procedure_template_origin_requirements::organization_namespace_id,
        procedure_template_origin_requirements::organization_id
    );
    impl ::diesel_builders::ValidateRecord<procedure_template_origin_requirements::table>
    for <procedure_template_origin_requirements::table as ::diesel_builders::TableExt>::NewValues {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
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
            ProcedureTemplateOriginRequirementKey { namespace_id: self.namespace_id, id: self.id }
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
            + ::diesel_builders::SetColumn<procedure_template_origin_requirements::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_origin_requirements::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateOriginRequirementKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_origin_requirements::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_origin_requirements::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_origin_requirements` row from one key on its
    /// builder.
    pub trait TrySetProcedureTemplateOriginRequirementKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateOriginRequirementKey,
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
            key: ProcedureTemplateOriginRequirementKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateOriginRequirementKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_origin_requirements::table>
            + ::diesel_builders::TrySetColumn<procedure_template_origin_requirements::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_origin_requirements::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_requirements::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_origin_requirements::id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateOriginRequirementKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_requirements::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateOriginRequirementKey>
        for (
            procedure_template_origin_requirements::namespace_id,
            procedure_template_origin_requirements::id,
        )
    {
        type Output =
            <(
                procedure_template_origin_requirements::namespace_id,
                procedure_template_origin_requirements::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateOriginRequirementKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_value_declarations::origin_presences
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_requirements,
        ::aps_resources::procedure_templates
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
    #[diesel(primary_key(namespace_id, id))]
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
        ::aps_value_declarations::parameter_value_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_resources::procedure_templates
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
pub mod procedure_template_property_variables_model {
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
    /// A variable of a template that reads or writes a property of the model or
    /// the asset another variable of that template holds.
    #[diesel(primary_key(variable_namespace_id, variable_id))]
    #[table_model(
        foreign_key(
            (resource_namespace_id, resource_id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(
        foreign_key(
            (variable_namespace_id, variable_id, resource_namespace_id, resource_id),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_variable_namespace_id,
                asset_variable_id,
                resource_namespace_id,
                resource_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (property_namespace_id, property_id),
            (
                ::aps_value_declarations::model_property_declarations::namespace_id,
                ::aps_value_declarations::model_property_declarations::id
            )
        )
    )]
    #[diesel(table_name = procedure_template_property_variables)]
    pub struct ProcedureTemplatePropertyVariable {
        /// Namespace of `variable_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable reading or writing the property.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Template owning both variables.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_variable_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable holding the model or the asset whose property is read.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `property_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        property_namespace_id: ::rosetta_uuid::Uuid,
        /// Property declaration the variable reads or writes.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        property_id: ::rosetta_uuid::Uuid,
        /// Whether the run writes the property of its asset.
        #[table_model(database_default)]
        writes: bool,
    }
    impl ProcedureTemplatePropertyVariable {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplatePropertyVariableKey {
            ProcedureTemplatePropertyVariableKey {
                variable_namespace_id: self.variable_namespace_id,
                variable_id: self.variable_id,
            }
        }
        /// Returns the key of the `resources` row that foreign key
        /// `procedure_template_property_variables (resource_namespace_id,
        /// resource_id) REFERENCES resources (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn resource_key(&self) -> ::aps_resources::ResourceKey {
            ::aps_resources::ResourceKey {
                namespace_id: self.resource_namespace_id,
                id: self.resource_id,
            }
        }
        /// Returns the key of the `model_property_declarations` row that
        /// foreign key `procedure_template_property_variables
        /// (property_namespace_id, property_id) REFERENCES
        /// model_property_declarations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn property_key(&self) -> ::aps_value_declarations::ModelPropertyDeclarationKey {
            ::aps_value_declarations::ModelPropertyDeclarationKey {
                namespace_id: self.property_namespace_id,
                id: self.property_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_property_variables`.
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
    pub struct ProcedureTemplatePropertyVariableKey {
        /// The `variable_namespace_id` column of the key.
        pub variable_namespace_id: ::rosetta_uuid::Uuid,
        /// The `variable_id` column of the key.
        pub variable_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_property_variables` row
    /// from one key on its builder.
    pub trait SetProcedureTemplatePropertyVariableKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplatePropertyVariableKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplatePropertyVariableKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplatePropertyVariableKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_property_variables::table>
            + ::diesel_builders::SetColumn<
                procedure_template_property_variables::variable_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_property_variables::variable_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplatePropertyVariableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::variable_namespace_id,
            >::set_column(self, key.variable_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::variable_id,
            >::set_column(self, key.variable_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplatePropertyVariableKey>
        for (
            procedure_template_property_variables::variable_namespace_id,
            procedure_template_property_variables::variable_id,
        )
    {
        type Output =
            <(
                procedure_template_property_variables::variable_namespace_id,
                procedure_template_property_variables::variable_id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplatePropertyVariableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.variable_namespace_id, key.variable_id),
            )
        }
    }
    /// Sets the `resource_namespace_id, resource_id` columns of a
    /// `procedure_template_property_variables` row from one key on its builder.
    pub trait SetProcedureTemplatePropertyVariableResourceKey: Sized {
        /// Sets `resource_namespace_id`, `resource_id` from `key`.
        fn resource_key_ref(&mut self, key: ::aps_resources::ResourceKey) -> &mut Self;
        /// Sets `resource_namespace_id`, `resource_id` from `key`.
        #[inline]
        #[must_use]
        fn resource_key(mut self, key: ::aps_resources::ResourceKey) -> Self {
            self.resource_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplatePropertyVariableResourceKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_property_variables::resource_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_property_variables::resource_id>,
    {
        #[inline]
        fn resource_key_ref(&mut self, key: ::aps_resources::ResourceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::resource_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::resource_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Sets the `property_namespace_id, property_id` columns of a
    /// `procedure_template_property_variables` row from one key on its builder.
    pub trait SetProcedureTemplatePropertyVariablePropertyKey: Sized {
        /// Sets `property_namespace_id`, `property_id` from `key`.
        fn property_key_ref(
            &mut self,
            key: ::aps_value_declarations::ModelPropertyDeclarationKey,
        ) -> &mut Self;
        /// Sets `property_namespace_id`, `property_id` from `key`.
        #[inline]
        #[must_use]
        fn property_key(
            mut self,
            key: ::aps_value_declarations::ModelPropertyDeclarationKey,
        ) -> Self {
            self.property_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplatePropertyVariablePropertyKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_property_variables::property_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_property_variables::property_id>,
    {
        #[inline]
        fn property_key_ref(
            &mut self,
            key: ::aps_value_declarations::ModelPropertyDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::property_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::property_id,
            >::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_property_variables,
        ::aps_value_declarations::model_property_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_property_variables,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_property_variables,
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_template_property_variables_model::*;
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
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key((direction_id), (::aps_value_declarations::variable_directions::id))
    )]
    #[table_model(
        foreign_key(
            (procedure_template_namespace_id, procedure_template_id),
            (
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                previous_of_variable_namespace_id,
                previous_of_variable_id,
                procedure_template_namespace_id,
                procedure_template_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
            )
        )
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
        #[same_as(aps_value_declarations::value_declarations::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template declaring the variable, which owns the declaration.
        #[same_as(aps_value_declarations::value_declarations::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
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
        procedure_template_variables::name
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
            ProcedureTemplateVariableKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_templates` row that foreign key
        /// `procedure_template_variables (procedure_template_namespace_id,
        /// procedure_template_id) REFERENCES procedure_templates (namespace_id,
        /// id)` references.
        #[inline]
        #[must_use]
        pub fn procedure_template_key(&self) -> ::aps_resources::ProcedureTemplateKey {
            ::aps_resources::ProcedureTemplateKey {
                namespace_id: self.procedure_template_namespace_id,
                id: self.procedure_template_id,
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
            + ::diesel_builders::SetColumn<procedure_template_variables::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_variables::id>
            + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::namespace_id>
            + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateVariableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_variables::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_variables::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_variables` row
    /// from one key on its builder.
    pub trait TrySetProcedureTemplateVariableKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateVariableKey,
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
            key: ProcedureTemplateVariableKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateVariableKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_variables::table>
            + ::diesel_builders::TrySetColumn<procedure_template_variables::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_variables::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_value_declarations::value_declarations::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_value_declarations::value_declarations::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_variables::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_template_variables::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_value_declarations::value_declarations::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_value_declarations::value_declarations::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateVariableKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_variables::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_variables::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_value_declarations::value_declarations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_value_declarations::value_declarations::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<ProcedureTemplateVariableKey> for ::aps_value_declarations::ValueDeclarationKey {
        #[inline]
        fn from(key: ProcedureTemplateVariableKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateVariableKey>
        for (procedure_template_variables::namespace_id, procedure_template_variables::id)
    {
        type Output = <(
            procedure_template_variables::namespace_id,
            procedure_template_variables::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateVariableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `procedure_template_namespace_id, procedure_template_id`
    /// columns of a `procedure_template_variables` row from one key on its
    /// builder.
    pub trait SetProcedureTemplateVariableProcedureTemplateKey: Sized {
        /// Sets `procedure_template_namespace_id`, `procedure_template_id` from
        /// `key`.
        fn procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `procedure_template_namespace_id`, `procedure_template_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn procedure_template_key(mut self, key: ::aps_resources::ProcedureTemplateKey) -> Self {
            self.procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateVariableProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_variables::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_variables::procedure_template_id>,
    {
        #[inline]
        fn procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_variables::procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_variables::procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `procedure_template_namespace_id,
    /// procedure_template_id` columns of a `procedure_template_variables` row
    /// from one key on its builder.
    pub trait TrySetProcedureTemplateVariableProcedureTemplateKey: Sized {
        /// Checks and sets `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_procedure_template_key(
            mut self,
            key: ::aps_resources::ProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateVariableProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                procedure_template_variables::procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_variables::procedure_template_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_variables::procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_variables::procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_variables::procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_variables::procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_variables,
        ::aps_resources::procedure_templates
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
    #[diesel(belongs_to(aps_resources::TableName, foreign_key = table_name_id))]
    #[diesel(
        belongs_to(aps_value_declarations::QuantityKind, foreign_key = quantity_kind_id)
    )]
    #[diesel(
        belongs_to(
            aps_value_declarations::RangeEnforcement,
            foreign_key = range_enforcement_id
        )
    )]
    #[diesel(belongs_to(aps_resources::SlotRole, foreign_key = role_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key((quantity_kind_id), (::aps_value_declarations::quantity_kinds::id))
    )]
    #[table_model(
        foreign_key(
            (range_enforcement_id),
            (::aps_value_declarations::range_enforcements::id)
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
                ::aps_value_declarations::value_kinds::id,
                ::aps_value_declarations::value_kinds::storage_id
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
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the declaration.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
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
        /// Namespace of `resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Resource owning the declaration, `NULL` for a catalog function
        /// parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: Option<::rosetta_uuid::Uuid>,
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
        /// Whether the value may be absent.
        #[table_model(database_default)]
        #[infallible]
        nullable: bool,
        /// Kind of quantity a number measures.
        #[infallible]
        quantity_kind_id: Option<String>,
        /// UCUM code of the unit a number is held in.
        unit: Option<String>,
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
        #[infallible]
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
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::table_name_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::value_kind_id,
        value_declarations::storage_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::resource_namespace_id,
        value_declarations::resource_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::value_kind_id,
        value_declarations::storage_id,
        value_declarations::resource_namespace_id,
        value_declarations::resource_id
    );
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
            if minimum_float.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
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
            if maximum_float
                .partial_cmp(&f64::NEG_INFINITY)
                .is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::value_declarations::maximum_float::NAME],
                    "maximum_float > '-Infinity'::DOUBLE PRECISION",
                ));
            }
            if maximum_float.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_gt) {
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
            if tolerance_percentage <= &0f64 {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_declarations::tolerance_percentage::NAME,
                    0f64,
                ));
            }
            if tolerance_percentage > &100f64 {
                return Err(::validation_errors::ValidationError::smaller_than_value(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_declarations::tolerance_percentage::NAME,
                    100f64,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<value_declarations::default_float>
        for <value_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(default_float: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if default_float
                .partial_cmp(&f64::NEG_INFINITY)
                .is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::value_declarations::default_float::NAME],
                    "default_float > '-Infinity'::DOUBLE PRECISION",
                ));
            }
            if default_float.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::value_declarations::default_float::NAME],
                    "default_float < 'Infinity'::DOUBLE PRECISION",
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
            Ok(())
        }
    }
    impl ValueDeclaration {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ValueDeclarationKey {
            ValueDeclarationKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `value_declarations (asset_model_namespace_id, asset_model_id)
        /// REFERENCES asset_models (namespace_id, id)` references, or `None`
        /// while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn asset_model_key(&self) -> Option<::aps_resources::AssetModelKey> {
            Some(::aps_resources::AssetModelKey {
                namespace_id: self.asset_model_namespace_id?,
                id: self.asset_model_id?,
            })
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
            + ::diesel_builders::SetColumn<value_declarations::namespace_id>
            + ::diesel_builders::SetColumn<value_declarations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ValueDeclarationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<value_declarations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<value_declarations::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `value_declarations` row from one
    /// key on its builder.
    pub trait TrySetValueDeclarationKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ValueDeclarationKey,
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
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<value_declarations::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<value_declarations::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ValueDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<value_declarations::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<value_declarations::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ValueDeclarationKey>
        for (value_declarations::namespace_id, value_declarations::id)
    {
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
    /// Sets the `asset_model_namespace_id, asset_model_id` columns of a
    /// `value_declarations` row from one key on its builder.
    pub trait SetValueDeclarationAssetModelKey: Sized {
        /// Sets `asset_model_namespace_id`, `asset_model_id` from `key`.
        fn asset_model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self;
        /// Sets `asset_model_namespace_id`, `asset_model_id` from `key`.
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
        fn asset_model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                value_declarations::asset_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<value_declarations::asset_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `asset_model_namespace_id, asset_model_id` columns
    /// of a `value_declarations` row from one key on its builder.
    pub trait TrySetValueDeclarationAssetModelKey: Sized {
        /// Checks and sets `asset_model_namespace_id`, `asset_model_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `asset_model_namespace_id`, `asset_model_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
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
            <T as ::diesel_builders::ValidateColumn<value_declarations::asset_model_id>>::Error,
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
            ::diesel_builders::TrySetColumn::<value_declarations::asset_model_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_resources::asset_models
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
        ::aps_resources::slot_roles
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_resources::table_names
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
