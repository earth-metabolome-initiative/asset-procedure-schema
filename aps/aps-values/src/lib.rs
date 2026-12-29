#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_values;
pub mod asset_value_inheritances_model {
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
    /// An asset value taking its asset from an asset value of another frame.
    #[diesel(primary_key(namespace_id, id))]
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
            (
                resource_namespace_id,
                resource_id,
                value_namespace_id,
                value_id,
                storage_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::namespace_id,
                ::aps_values::values::id,
                ::aps_values::values::storage_id,
                ::aps_values::values::organization_namespace_id,
                ::aps_values::values::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_resource_namespace_id,
                parent_resource_id,
                parent_value_namespace_id,
                parent_value_id,
                parent_storage_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::namespace_id,
                ::aps_values::values::id,
                ::aps_values::values::storage_id,
                ::aps_values::values::organization_namespace_id,
                ::aps_values::values::organization_id
            )
        )
    )]
    #[diesel(table_name = asset_value_inheritances)]
    pub struct AssetValueInheritance {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the inheritance.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the resource that owns the inheriting
        /// value.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Constant `asset`, the storage of `value_id`.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        storage_id: ::aps_public_value_storage::ValueStorage,
        /// Namespace of `value_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_namespace_id: ::rosetta_uuid::Uuid,
        /// Asset value inheriting the asset.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_id: ::rosetta_uuid::Uuid,
        /// Namespace of `resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the inheriting value.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_value_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_value_namespace_id: ::rosetta_uuid::Uuid,
        /// Asset value the asset is inherited from.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_value_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the inherited value.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_resource_id: ::rosetta_uuid::Uuid,
        /// Constant `asset`, the storage of `parent_value_id`.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        parent_storage_id: ::aps_public_value_storage::ValueStorage,
    }
    ::diesel_builders::prelude::unique_index!(
        asset_value_inheritances::resource_namespace_id,
        asset_value_inheritances::resource_id,
        asset_value_inheritances::value_namespace_id,
        asset_value_inheritances::value_id
    );
    impl AssetValueInheritance {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetValueInheritanceKey {
            AssetValueInheritanceKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `asset_value_inheritances`.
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
    pub struct AssetValueInheritanceKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_value_inheritances` row from one key on
    /// its builder.
    pub trait SetAssetValueInheritanceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetValueInheritanceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetValueInheritanceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetValueInheritanceKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_value_inheritances::table>
            + ::diesel_builders::SetColumn<asset_value_inheritances::namespace_id>
            + ::diesel_builders::SetColumn<asset_value_inheritances::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetValueInheritanceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_value_inheritances::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_value_inheritances::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetValueInheritanceKey>
        for (asset_value_inheritances::namespace_id, asset_value_inheritances::id)
    {
        type Output = <(
            asset_value_inheritances::namespace_id,
            asset_value_inheritances::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AssetValueInheritanceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_value_inheritances,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(asset_value_inheritances, ::aps_values::values);
}
pub use asset_value_inheritances_model::*;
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
    #[table_model(ancestors(aps_procedure_templates::value_declarations))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_procedure_templates::UnitRule, foreign_key = unit_rule_id))]
    #[diesel(primary_key(owner_namespace_id, owner_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (catalog_function_id, owner_namespace_id, owner_id),
            (
                ::aps_procedure_templates::catalog_functions::id,
                ::aps_procedure_templates::catalog_functions::owner_namespace_id,
                ::aps_procedure_templates::catalog_functions::owner_id
            )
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
        foreign_key((unit_rule_id), (::aps_procedure_templates::unit_rules::id))
    )]
    #[table_model(default(
        aps_procedure_templates::value_declarations::table_name_id,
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
    impl
        ::diesel_builders::GetColumn<
            aps_procedure_templates::value_declarations::owner_namespace_id,
        > for CatalogFunctionParameter
    {
        fn get_column_ref(
            &self,
        ) -> &<catalog_function_parameters::owner_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.owner_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::value_declarations::owner_id>
        for CatalogFunctionParameter
    {
        fn get_column_ref(
            &self,
        ) -> &<catalog_function_parameters::owner_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.owner_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::value_declarations::namespace_id>
        for CatalogFunctionParameter
    {
        fn get_column_ref(
            &self,
        ) -> &<catalog_function_parameters::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::value_declarations::id>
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
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::value_declarations::owner_id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::value_declarations::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::value_declarations::id>,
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
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::value_declarations::owner_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::value_declarations::id,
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
            + ::diesel_builders::TrySetColumn<catalog_function_parameters::owner_namespace_id>
            + ::diesel_builders::TrySetColumn<catalog_function_parameters::owner_id>
            + ::diesel_builders::TrySetColumn<catalog_function_parameters::namespace_id>
            + ::diesel_builders::TrySetColumn<catalog_function_parameters::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::value_declarations::owner_id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::value_declarations::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::value_declarations::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                catalog_function_parameters::owner_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<catalog_function_parameters::owner_id>>::Error,
        >,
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
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::value_declarations::owner_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::value_declarations::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::value_declarations::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: CatalogFunctionParameterKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                catalog_function_parameters::owner_namespace_id,
            >::try_set_column(self, key.owner_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                catalog_function_parameters::owner_id,
            >::try_set_column(self, key.owner_id)?;
            ::diesel_builders::TrySetColumn::<
                catalog_function_parameters::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<catalog_function_parameters::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
            >::try_set_column(self, key.owner_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::value_declarations::owner_id,
            >::try_set_column(self, key.owner_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::value_declarations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::value_declarations::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<CatalogFunctionParameterKey> for ::aps_procedure_templates::ValueDeclarationKey {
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
        ::aps_procedure_templates::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_function_parameters,
        ::aps_procedure_templates::unit_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_function_parameters,
        ::aps_procedure_templates::value_declarations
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
                ::aps_values::procedure_template_constraints::namespace_id,
                ::aps_values::procedure_template_constraints::id,
                ::aps_values::procedure_template_constraints::procedure_template_namespace_id,
                ::aps_values::procedure_template_constraints::procedure_template_id,
                ::aps_values::procedure_template_constraints::catalog_function_id,
                ::aps_values::procedure_template_constraints::organization_namespace_id,
                ::aps_values::procedure_template_constraints::organization_id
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
                ::aps_values::procedure_template_constraint_arguments::constraint_namespace_id,
                ::aps_values::procedure_template_constraint_arguments::constraint_id,
                ::aps_values::procedure_template_constraint_arguments::procedure_template_namespace_id,
                ::aps_values::procedure_template_constraint_arguments::procedure_template_id,
                ::aps_values::procedure_template_constraint_arguments::position,
                ::aps_values::procedure_template_constraint_arguments::fixed,
                ::aps_values::procedure_template_constraint_arguments::organization_namespace_id,
                ::aps_values::procedure_template_constraint_arguments::organization_id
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
                ::aps_values::catalog_function_parameters::owner_namespace_id,
                ::aps_values::catalog_function_parameters::owner_id,
                ::aps_values::catalog_function_parameters::namespace_id,
                ::aps_values::catalog_function_parameters::id,
                ::aps_values::catalog_function_parameters::catalog_function_id,
                ::aps_values::catalog_function_parameters::position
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
    /// Checks and sets the primary key of a
    /// `procedure_template_constraint_argument_values` row from one key on its
    /// builder.
    pub trait TrySetProcedureTemplateConstraintArgumentValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateConstraintArgumentValueKey,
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
            key: ProcedureTemplateConstraintArgumentValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateConstraintArgumentValueKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_template_constraint_argument_values::table,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_constraint_argument_values::procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_constraint_argument_values::procedure_template_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_constraint_argument_values::namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_constraint_argument_values::id>
            + ::diesel_builders::TrySetColumn<::aps_values::values::resource_namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_values::values::resource_id>
            + ::diesel_builders::TrySetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_values::values::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_constraint_argument_values::procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_constraint_argument_values::procedure_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_constraint_argument_values::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_constraint_argument_values::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_values::values::resource_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_values::values::resource_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_values::values::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_values::values::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateConstraintArgumentValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_constraint_argument_values::procedure_template_namespace_id,
            >::try_set_column(self, key.procedure_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_constraint_argument_values::procedure_template_id,
            >::try_set_column(self, key.procedure_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_constraint_argument_values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_constraint_argument_values::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_values::values::resource_namespace_id,
            >::try_set_column(self, key.procedure_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_values::values::resource_id>::try_set_column(
                self,
                key.procedure_template_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_values::values::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_values::values::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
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
        ::aps_values::catalog_function_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_argument_values,
        ::aps_values::procedure_template_constraint_arguments
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_argument_values,
        ::aps_values::procedure_template_constraints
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
                ::aps_values::procedure_template_constraints::namespace_id,
                ::aps_values::procedure_template_constraints::id,
                ::aps_values::procedure_template_constraints::procedure_template_namespace_id,
                ::aps_values::procedure_template_constraints::procedure_template_id,
                ::aps_values::procedure_template_constraints::organization_namespace_id,
                ::aps_values::procedure_template_constraints::organization_id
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
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
                ::aps_procedure_templates::value_declarations::owner_id,
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::organization_namespace_id,
                ::aps_procedure_templates::value_declarations::organization_id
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
            + ::diesel_builders::TrySetColumn<
                procedure_template_constraint_arguments::procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_constraint_arguments::procedure_template_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_constraint_arguments::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_constraint_arguments::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_constraint_arguments::procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_constraint_arguments::procedure_template_id,
            >>::Error,
        >,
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
                procedure_template_constraint_arguments::procedure_template_namespace_id,
            >::try_set_column(self, key.procedure_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_constraint_arguments::procedure_template_id,
            >::try_set_column(self, key.procedure_template_id)?;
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
        ::aps_values::procedure_template_constraints
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_arguments,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_arguments,
        ::aps_procedure_templates::value_declarations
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
            aps_procedure_templates::CatalogFunction,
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
        foreign_key(
            (catalog_function_id),
            (::aps_procedure_templates::catalog_functions::id)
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
        ::aps_procedure_templates::catalog_functions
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
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_values::procedure_template_origin_conditions::namespace_id,
                ::aps_values::procedure_template_origin_conditions::id,
                ::aps_values::procedure_template_origin_conditions::procedure_template_namespace_id,
                ::aps_values::procedure_template_origin_conditions::procedure_template_id,
                ::aps_values::procedure_template_origin_conditions::required_template_namespace_id,
                ::aps_values::procedure_template_origin_conditions::required_template_id,
                ::aps_values::procedure_template_origin_conditions::organization_namespace_id,
                ::aps_values::procedure_template_origin_conditions::organization_id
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
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
                ::aps_procedure_templates::value_declarations::owner_id,
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::organization_namespace_id,
                ::aps_procedure_templates::value_declarations::organization_id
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
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
                ::aps_procedure_templates::value_declarations::owner_id,
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id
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
        pub fn origin_variable_key(
            &self,
        ) -> Option<::aps_procedure_templates::ValueDeclarationKey> {
            Some(::aps_procedure_templates::ValueDeclarationKey {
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
                procedure_template_origin_condition_arguments::procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_condition_arguments::procedure_template_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_condition_arguments::namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_origin_condition_arguments::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_arguments::procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_arguments::procedure_template_id,
            >>::Error,
        >,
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
                procedure_template_origin_condition_arguments::procedure_template_namespace_id,
            >::try_set_column(self, key.procedure_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_arguments::procedure_template_id,
            >::try_set_column(self, key.procedure_template_id)?;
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
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `required_template_namespace_id`, `required_template_id`,
        /// `origin_variable_namespace_id`, `origin_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn origin_variable_key(
            mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> Self {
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
            key: ::aps_procedure_templates::ValueDeclarationKey,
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
    /// Checks and sets the `required_template_namespace_id,
    /// required_template_id, origin_variable_namespace_id, origin_variable_id`
    /// columns of a `procedure_template_origin_condition_arguments` row from
    /// one key on its builder.
    pub trait TrySetProcedureTemplateOriginConditionArgumentOriginVariableKey: Sized {
        /// Checks and sets `required_template_namespace_id`,
        /// `required_template_id`, `origin_variable_namespace_id`,
        /// `origin_variable_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_origin_variable_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `required_template_namespace_id`,
        /// `required_template_id`, `origin_variable_namespace_id`,
        /// `origin_variable_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_origin_variable_key(
            mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_origin_variable_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateOriginConditionArgumentOriginVariableKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                procedure_template_origin_condition_arguments::required_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_condition_arguments::required_template_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_condition_arguments::origin_variable_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_condition_arguments::origin_variable_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_arguments::required_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_arguments::required_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_arguments::origin_variable_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_arguments::origin_variable_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_origin_variable_key_ref(
            &mut self,
            key: ::aps_procedure_templates::ValueDeclarationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_arguments::required_template_namespace_id,
            >::try_set_column(self, key.owner_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_arguments::required_template_id,
            >::try_set_column(self, key.owner_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_arguments::origin_variable_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_arguments::origin_variable_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_values::procedure_template_origin_conditions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_arguments,
        ::aps_procedure_templates::value_declarations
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
                ::aps_values::procedure_template_origin_conditions::namespace_id,
                ::aps_values::procedure_template_origin_conditions::id,
                ::aps_values::procedure_template_origin_conditions::procedure_template_namespace_id,
                ::aps_values::procedure_template_origin_conditions::procedure_template_id,
                ::aps_values::procedure_template_origin_conditions::catalog_function_id,
                ::aps_values::procedure_template_origin_conditions::organization_namespace_id,
                ::aps_values::procedure_template_origin_conditions::organization_id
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
                ::aps_values::procedure_template_origin_condition_arguments::condition_namespace_id,
                ::aps_values::procedure_template_origin_condition_arguments::condition_id,
                ::aps_values::procedure_template_origin_condition_arguments::procedure_template_namespace_id,
                ::aps_values::procedure_template_origin_condition_arguments::procedure_template_id,
                ::aps_values::procedure_template_origin_condition_arguments::position,
                ::aps_values::procedure_template_origin_condition_arguments::fixed,
                ::aps_values::procedure_template_origin_condition_arguments::organization_namespace_id,
                ::aps_values::procedure_template_origin_condition_arguments::organization_id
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
                ::aps_values::catalog_function_parameters::owner_namespace_id,
                ::aps_values::catalog_function_parameters::owner_id,
                ::aps_values::catalog_function_parameters::namespace_id,
                ::aps_values::catalog_function_parameters::id,
                ::aps_values::catalog_function_parameters::catalog_function_id,
                ::aps_values::catalog_function_parameters::position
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
    /// Checks and sets the primary key of a
    /// `procedure_template_origin_condition_values` row from one key on its
    /// builder.
    pub trait TrySetProcedureTemplateOriginConditionValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateOriginConditionValueKey,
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
            key: ProcedureTemplateOriginConditionValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateOriginConditionValueKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = procedure_template_origin_condition_values::table,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_condition_values::procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_condition_values::procedure_template_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_origin_condition_values::namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_origin_condition_values::id>
            + ::diesel_builders::TrySetColumn<::aps_values::values::resource_namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_values::values::resource_id>
            + ::diesel_builders::TrySetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_values::values::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_values::procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_values::procedure_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_values::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_origin_condition_values::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_values::values::resource_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_values::values::resource_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_values::values::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_values::values::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateOriginConditionValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_values::procedure_template_namespace_id,
            >::try_set_column(self, key.procedure_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_values::procedure_template_id,
            >::try_set_column(self, key.procedure_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_origin_condition_values::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_values::values::resource_namespace_id,
            >::try_set_column(self, key.procedure_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_values::values::resource_id>::try_set_column(
                self,
                key.procedure_template_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_values::values::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_values::values::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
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
        ::aps_values::catalog_function_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_values::procedure_template_origin_condition_arguments
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_condition_values,
        ::aps_values::procedure_template_origin_conditions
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
            aps_procedure_templates::CatalogFunction,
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
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedure_template_origin_requirements::namespace_id,
                ::aps_users::procedure_template_origin_requirements::id,
                ::aps_users::procedure_template_origin_requirements::procedure_template_namespace_id,
                ::aps_users::procedure_template_origin_requirements::procedure_template_id,
                ::aps_users::procedure_template_origin_requirements::required_template_namespace_id,
                ::aps_users::procedure_template_origin_requirements::required_template_id,
                ::aps_users::procedure_template_origin_requirements::organization_namespace_id,
                ::aps_users::procedure_template_origin_requirements::organization_id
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
            (catalog_function_id),
            (::aps_procedure_templates::catalog_functions::id)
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
        ::aps_procedure_templates::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_conditions,
        ::aps_users::procedure_template_origin_requirements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_origin_conditions,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_origin_conditions_model::*;
pub mod value_deviations_model {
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
    /// Why a value outside a strict range of its declaration is kept.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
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
            (resource_namespace_id, resource_id, value_namespace_id, value_id),
            (
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::namespace_id,
                ::aps_values::values::id
            )
        )
    )]
    #[diesel(table_name = value_deviations)]
    pub struct ValueDeviation {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the deviation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the resource that owns the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `value_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_namespace_id: ::rosetta_uuid::Uuid,
        /// Value the deviation keeps.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_id: ::rosetta_uuid::Uuid,
        /// Namespace of `resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Why the value is kept.
        reason: String,
    }
    ::diesel_builders::prelude::unique_index!(
        value_deviations::resource_namespace_id,
        value_deviations::resource_id,
        value_deviations::value_namespace_id,
        value_deviations::value_id
    );
    impl ::diesel_builders::ValidateColumn<value_deviations::reason>
        for <value_deviations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::value_deviations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_deviations::reason::NAME,
                ));
            }
            if reason.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::value_deviations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_deviations::reason::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ValueDeviation {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ValueDeviationKey {
            ValueDeviationKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `values` row that foreign key
        /// `value_deviations (resource_namespace_id, resource_id,
        /// value_namespace_id, value_id) REFERENCES values
        /// (resource_namespace_id, resource_id, namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn value_key(&self) -> ::aps_values::ValueKey {
            ::aps_values::ValueKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                namespace_id: self.value_namespace_id,
                id: self.value_id,
            }
        }
    }
    /// The primary key of a row of `value_deviations`.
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
    pub struct ValueDeviationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `value_deviations` row from one key on its
    /// builder.
    pub trait SetValueDeviationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ValueDeviationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ValueDeviationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetValueDeviationKey for T
    where
        T: ::diesel::associations::HasTable<Table = value_deviations::table>
            + ::diesel_builders::SetColumn<value_deviations::namespace_id>
            + ::diesel_builders::SetColumn<value_deviations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ValueDeviationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<value_deviations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<value_deviations::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `value_deviations` row from one key
    /// on its builder.
    pub trait TrySetValueDeviationKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ValueDeviationKey,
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
            key: ValueDeviationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetValueDeviationKey for T
    where
        T: ::diesel::associations::HasTable<Table = value_deviations::table>
            + ::diesel_builders::TrySetColumn<value_deviations::namespace_id>
            + ::diesel_builders::TrySetColumn<value_deviations::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<value_deviations::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<value_deviations::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ValueDeviationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<value_deviations::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<value_deviations::id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ValueDeviationKey>
        for (value_deviations::namespace_id, value_deviations::id)
    {
        type Output = <(
            value_deviations::namespace_id,
            value_deviations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ValueDeviationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `resource_namespace_id, resource_id, value_namespace_id,
    /// value_id` columns of a `value_deviations` row from one key on its
    /// builder.
    pub trait SetValueDeviationValueKey: Sized {
        /// Sets `resource_namespace_id`, `resource_id`, `value_namespace_id`,
        /// `value_id` from `key`.
        fn value_key_ref(&mut self, key: ::aps_values::ValueKey) -> &mut Self;
        /// Sets `resource_namespace_id`, `resource_id`, `value_namespace_id`,
        /// `value_id` from `key`.
        #[inline]
        #[must_use]
        fn value_key(mut self, key: ::aps_values::ValueKey) -> Self {
            self.value_key_ref(key);
            self
        }
    }
    impl<T> SetValueDeviationValueKey for T
    where
        T: ::diesel_builders::SetColumn<value_deviations::resource_namespace_id>
            + ::diesel_builders::SetColumn<value_deviations::resource_id>
            + ::diesel_builders::SetColumn<value_deviations::value_namespace_id>
            + ::diesel_builders::SetColumn<value_deviations::value_id>,
    {
        #[inline]
        fn value_key_ref(&mut self, key: ::aps_values::ValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<value_deviations::resource_namespace_id>::set_column(
                self,
                key.resource_namespace_id,
            );
            ::diesel_builders::SetColumn::<value_deviations::resource_id>::set_column(
                self,
                key.resource_id,
            );
            ::diesel_builders::SetColumn::<value_deviations::value_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<value_deviations::value_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `resource_namespace_id, resource_id,
    /// value_namespace_id, value_id` columns of a `value_deviations` row from
    /// one key on its builder.
    pub trait TrySetValueDeviationValueKey: Sized {
        /// Checks and sets `resource_namespace_id`, `resource_id`,
        /// `value_namespace_id`, `value_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_value_key_ref(
            &mut self,
            key: ::aps_values::ValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `resource_namespace_id`, `resource_id`,
        /// `value_namespace_id`, `value_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_value_key(
            mut self,
            key: ::aps_values::ValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_value_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetValueDeviationValueKey for T
    where
        T: ::diesel_builders::TrySetColumn<value_deviations::resource_namespace_id>
            + ::diesel_builders::TrySetColumn<value_deviations::resource_id>
            + ::diesel_builders::TrySetColumn<value_deviations::value_namespace_id>
            + ::diesel_builders::TrySetColumn<value_deviations::value_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                value_deviations::resource_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                value_deviations::resource_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                value_deviations::value_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<value_deviations::value_id>>::Error,
        >,
    {
        #[inline]
        fn try_value_key_ref(
            &mut self,
            key: ::aps_values::ValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                value_deviations::resource_namespace_id,
            >::try_set_column(self, key.resource_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                value_deviations::resource_id,
            >::try_set_column(self, key.resource_id)?;
            ::diesel_builders::TrySetColumn::<
                value_deviations::value_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                value_deviations::value_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(value_deviations, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(value_deviations, ::aps_values::values);
}
pub use value_deviations_model::*;
pub mod values_model {
    #[derive(
        Clone,
        Debug,
        PartialEq,
        ::serde::Serialize,
        ::serde::Deserialize,
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// A value of a declaration, owned by a run, a model, an asset or a
    /// template, whose owner row the table of `table_name_id` holds.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_resources::TableName, foreign_key = table_name_id))]
    #[diesel(primary_key(resource_namespace_id, resource_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                resource_namespace_id,
                resource_id,
                owner_kind
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::kind
            )
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key(
            (
                declaration_owner_namespace_id,
                declaration_owner_id,
                declaration_namespace_id,
                declaration_id,
                value_kind_id,
                storage_id
            ),
            (
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
                ::aps_procedure_templates::value_declarations::owner_id,
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::value_kind_id,
                ::aps_procedure_templates::value_declarations::storage_id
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
                role_id
            ),
            (
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
                ::aps_procedure_templates::value_declarations::owner_id,
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::role_id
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
                maximum_length
            ),
            (
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
                ::aps_procedure_templates::value_declarations::owner_id,
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::maximum_length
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
                clock_checked
            ),
            (
                ::aps_procedure_templates::value_declarations::owner_namespace_id,
                ::aps_procedure_templates::value_declarations::owner_id,
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::clock_checked
            )
        )
    )]
    #[table_model(
        foreign_key(
            (value_kind_id, storage_id),
            (
                ::aps_procedure_templates::value_kinds::id,
                ::aps_procedure_templates::value_kinds::storage_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (bound_asset_model_namespace_id, bound_asset_model_id),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                bound_asset_namespace_id,
                bound_asset_id,
                bound_asset_model_copy_namespace_id,
                bound_asset_model_copy_id
            ),
            (
                ::aps_assets::assets::namespace_id,
                ::aps_assets::assets::id,
                ::aps_assets::assets::model_namespace_id,
                ::aps_assets::assets::model_id
            )
        )
    )]
    #[diesel(table_name = values)]
    pub struct Value {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the resource that owns the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the value, a run, a model, an asset or a template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the owner, fixed to `'ownable'`.
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        owner_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Table holding the owner row of the value.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `declaration_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_namespace_id: ::rosetta_uuid::Uuid,
        /// Declaration the value is a value of.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_id: ::rosetta_uuid::Uuid,
        /// Namespace of `declaration_owner_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_owner_namespace_id: ::rosetta_uuid::Uuid,
        /// Owner of the declaration, a resource or, for a parameter, a catalog
        /// function.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_owner_id: ::rosetta_uuid::Uuid,
        /// Kind of the value.
        #[infallible]
        value_kind_id: String,
        /// Storage of `value_kind_id`.
        #[infallible]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        storage_id: ::aps_public_value_storage::ValueStorage,
        /// A number.
        float_value: Option<f64>,
        /// An integer.
        #[infallible]
        integer_value: Option<i64>,
        /// A boolean.
        #[infallible]
        boolean_value: Option<bool>,
        /// A text, a choice, a molecular formula or a JSON document.
        text_value: Option<String>,
        /// An instant.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        instant_value: Option<::rosetta_utc::TimestampUTC>,
        /// A point on the Earth.
        #[infallible]
        #[diesel(sql_type = ::sqlitegis::diesel::Geography)]
        point_value: Option<::sqlitegis::diesel::GeographyValue>,
        /// A UUID.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        uuid_value: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `bound_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Model of an asset value, or the model an `asset_model` value names.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `bound_asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Asset of an asset value, absent for an asset known by its model.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_asset_id: Option<::rosetta_uuid::Uuid>,
        /// `bound_asset_model_namespace_id` where `bound_asset_id` is present.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_asset_model_copy_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// `bound_asset_model_id` where `bound_asset_id` is present.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_asset_model_copy_id: Option<::rosetta_uuid::Uuid>,
        /// Role of the declaration, copied from it.
        #[infallible]
        role_id: Option<String>,
        /// Greatest number of characters of the declaration, copied from it.
        #[infallible]
        maximum_length: Option<i32>,
        /// Whether the declaration compares an instant with the clock of the
        /// server, copied from it.
        #[infallible]
        clock_checked: Option<bool>,
    }
    ::diesel_builders::prelude::unique_index!(
        values::resource_namespace_id,
        values::resource_id,
        values::namespace_id,
        values::id,
        values::table_name_id
    );
    ::diesel_builders::prelude::unique_index!(
        values::resource_namespace_id,
        values::resource_id,
        values::namespace_id,
        values::id,
        values::storage_id
    );
    ::diesel_builders::prelude::unique_index!(
        values::resource_namespace_id,
        values::resource_id,
        values::namespace_id,
        values::id,
        values::organization_namespace_id,
        values::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        values::resource_namespace_id,
        values::resource_id,
        values::namespace_id,
        values::id,
        values::storage_id,
        values::organization_namespace_id,
        values::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        values::resource_namespace_id,
        values::resource_id,
        values::namespace_id,
        values::id,
        values::organization_namespace_id,
        values::organization_id,
        values::declaration_owner_namespace_id,
        values::declaration_owner_id,
        values::declaration_namespace_id,
        values::declaration_id
    );
    impl ::diesel_builders::ValidateColumn<values::owner_kind>
        for <values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            owner_kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *owner_kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::values::owner_kind::NAME],
                    "owner_kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<values::float_value>
        for <values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(float_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*float_value)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::values::float_value::NAME],
                    "float_value > '-Infinity'::DOUBLE PRECISION",
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*float_value)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::values::float_value::NAME],
                    "float_value < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<values::text_value>
        for <values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(text_value: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if text_value.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::values::text_value::NAME,
                ));
            }
            if text_value.chars().count() > 65536usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::values::text_value::NAME,
                    65536usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<values::table>
        for <values::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(bound_asset_model_namespace_id), Some(bound_asset_model_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    values::bound_asset_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::bound_asset_model_id,
                >>::may_get_column_ref(self),
            )
                && (*bound_asset_model_namespace_id).is_none()
                    != (*bound_asset_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::values::bound_asset_model_namespace_id::NAME,
                            crate::values::bound_asset_model_id::NAME,
                        ],
                        "(bound_asset_model_namespace_id IS NULL) = (bound_asset_model_id IS NULL)",
                    ),
                );
            }
            if let (Some(bound_asset_namespace_id), Some(bound_asset_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    values::bound_asset_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::bound_asset_id,
                >>::may_get_column_ref(self),
            ) && (*bound_asset_namespace_id).is_none() != (*bound_asset_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::values::bound_asset_namespace_id::NAME,
                            crate::values::bound_asset_id::NAME,
                        ],
                        "(bound_asset_namespace_id IS NULL) = (bound_asset_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl Value {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ValueKey {
            ValueKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key `values
        /// (bound_asset_model_namespace_id, bound_asset_model_id) REFERENCES
        /// asset_models (namespace_id, id)` references, or `None` while one of
        /// its columns is null.
        #[inline]
        #[must_use]
        pub fn bound_asset_model_key(&self) -> Option<::aps_resources::AssetModelKey> {
            Some(::aps_resources::AssetModelKey {
                namespace_id: self.bound_asset_model_namespace_id?,
                id: self.bound_asset_model_id?,
            })
        }
    }
    /// The primary key of a row of `values`.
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
    pub struct ValueKey {
        /// The `resource_namespace_id` column of the key.
        pub resource_namespace_id: ::rosetta_uuid::Uuid,
        /// The `resource_id` column of the key.
        pub resource_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `values` row from one key on its builder.
    pub trait SetValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = values::table>
            + ::diesel_builders::SetColumn<values::resource_namespace_id>
            + ::diesel_builders::SetColumn<values::resource_id>
            + ::diesel_builders::SetColumn<values::namespace_id>
            + ::diesel_builders::SetColumn<values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<values::resource_namespace_id>::set_column(
                self,
                key.resource_namespace_id,
            );
            ::diesel_builders::SetColumn::<values::resource_id>::set_column(self, key.resource_id);
            ::diesel_builders::SetColumn::<values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<values::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `values` row from one key on its
    /// builder.
    pub trait TrySetValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(mut self, key: ValueKey) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = values::table>
            + ::diesel_builders::TrySetColumn<values::resource_namespace_id>
            + ::diesel_builders::TrySetColumn<values::resource_id>
            + ::diesel_builders::TrySetColumn<values::namespace_id>
            + ::diesel_builders::TrySetColumn<values::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<values::resource_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<values::resource_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<values::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<values::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<values::resource_namespace_id>::try_set_column(
                self,
                key.resource_namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<values::resource_id>::try_set_column(
                self,
                key.resource_id,
            )?;
            ::diesel_builders::TrySetColumn::<values::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<values::id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ValueKey>
        for (values::resource_namespace_id, values::resource_id, values::namespace_id, values::id)
    {
        type Output = <(
            values::resource_namespace_id,
            values::resource_id,
            values::namespace_id,
            values::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.resource_namespace_id, key.resource_id, key.namespace_id, key.id),
            )
        }
    }
    /// Sets the `bound_asset_model_namespace_id, bound_asset_model_id` columns
    /// of a `values` row from one key on its builder.
    pub trait SetValueBoundAssetModelKey: Sized {
        /// Sets `bound_asset_model_namespace_id`, `bound_asset_model_id` from
        /// `key`.
        fn bound_asset_model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self;
        /// Sets `bound_asset_model_namespace_id`, `bound_asset_model_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn bound_asset_model_key(mut self, key: ::aps_resources::AssetModelKey) -> Self {
            self.bound_asset_model_key_ref(key);
            self
        }
    }
    impl<T> SetValueBoundAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<values::bound_asset_model_namespace_id>
            + ::diesel_builders::SetColumn<values::bound_asset_model_id>,
    {
        #[inline]
        fn bound_asset_model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<values::bound_asset_model_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<values::bound_asset_model_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `bound_asset_model_namespace_id,
    /// bound_asset_model_id` columns of a `values` row from one key on its
    /// builder.
    pub trait TrySetValueBoundAssetModelKey: Sized {
        /// Checks and sets `bound_asset_model_namespace_id`,
        /// `bound_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_bound_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `bound_asset_model_namespace_id`,
        /// `bound_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_bound_asset_model_key(
            mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_bound_asset_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetValueBoundAssetModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<values::bound_asset_model_namespace_id>
            + ::diesel_builders::TrySetColumn<values::bound_asset_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<values::bound_asset_model_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<values::bound_asset_model_id>>::Error>,
    {
        #[inline]
        fn try_bound_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                values::bound_asset_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<values::bound_asset_model_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_resources::asset_models);
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_resources::table_names);
    ::diesel::allow_tables_to_appear_in_same_query!(
        values,
        ::aps_procedure_templates::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_procedure_templates::value_kinds);
}
pub use values_model::*;
