#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_value_kinds;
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
    #[diesel(belongs_to(aps_value_kinds::ValueKind, foreign_key = result_kind_id))]
    #[diesel(belongs_to(aps_value_kinds::CatalogFunctionUse, foreign_key = use_id))]
    #[diesel(belongs_to(aps_value_kinds::UnitRule, foreign_key = result_unit_rule_id))]
    #[table_model(foreign_key((result_kind_id), (::aps_value_kinds::value_kinds::id)))]
    #[table_model(foreign_key((use_id), (::aps_value_kinds::catalog_function_uses::id)))]
    #[table_model(
        foreign_key((result_unit_rule_id), (::aps_value_kinds::unit_rules::id))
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
        #[table_model(database_default)]
        #[infallible]
        result_unit_rule_id: Option<String>,
        /// Position of the number parameter whose unit a result under the rule
        /// `parameter` takes.
        #[table_model(database_default)]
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    catalog_functions::result_unit_position,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                        (result_kind_id.as_str() != "number")
                            && result_unit_rule_id.as_deref().is_none()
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
        ::aps_value_kinds::catalog_function_uses
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_functions,
        ::aps_value_kinds::unit_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_functions,
        ::aps_value_kinds::value_kinds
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
                ::aps_value_kinds::value_declarations::owner_namespace_id,
                ::aps_value_kinds::value_declarations::owner_id,
                ::aps_value_kinds::value_declarations::namespace_id,
                ::aps_value_kinds::value_declarations::id,
                ::aps_value_kinds::value_declarations::value_kind_id,
                ::aps_value_kinds::value_declarations::storage_id,
                ::aps_value_kinds::value_declarations::organization_namespace_id,
                ::aps_value_kinds::value_declarations::organization_id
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
                ::aps_value_kinds::value_declarations::owner_namespace_id,
                ::aps_value_kinds::value_declarations::owner_id,
                ::aps_value_kinds::value_declarations::namespace_id,
                ::aps_value_kinds::value_declarations::id,
                ::aps_value_kinds::value_declarations::organization_namespace_id,
                ::aps_value_kinds::value_declarations::organization_id,
                ::aps_value_kinds::value_declarations::archived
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
        ::aps_value_kinds::value_declarations
    );
}
pub use declaration_choices_model::*;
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
        /// UCUM code of a unit that measures the kind. A number is stored in
        /// the coherent SI unit of its declaration.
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
        belongs_to(aps_value_kinds::RangeEnforcement, foreign_key = range_enforcement_id)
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
                ::aps_value_kinds::catalog_functions::owner_namespace_id,
                ::aps_value_kinds::catalog_functions::owner_id
            )
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_table_names::table_names::id)))]
    #[table_model(
        foreign_key(
            (value_kind_id, storage_id),
            (
                ::aps_value_kinds::value_kinds::id,
                ::aps_value_kinds::value_kinds::storage_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (quantity_kind_id, ucum_code),
            (
                ::aps_value_kinds::quantity_kinds::id,
                ::aps_value_kinds::quantity_kinds::ucum_code
            )
        )
    )]
    #[table_model(
        foreign_key((range_enforcement_id), (::aps_value_kinds::range_enforcements::id))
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
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto organization owning the declaration, `NULL` for a catalog
        /// function parameter.
        #[table_model(database_default)]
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
        #[table_model(database_default)]
        #[infallible]
        quantity_kind_id: Option<String>,
        /// UCUM code copied from the named quantity kind.
        #[table_model(database_default)]
        #[infallible]
        ucum_code: Option<String>,
        /// UCUM code of the unit a number is entered and shown in. The number
        /// is stored in the coherent SI unit of this one.
        #[table_model(database_default)]
        unit: Option<String>,
        #[table_model(generated)]
        unit_text: String,
        /// Least number admitted, `-Infinity` without a lower bound.
        #[table_model(database_default)]
        minimum_float: Option<f64>,
        /// Greatest number admitted, `Infinity` without an upper bound.
        #[table_model(database_default)]
        maximum_float: Option<f64>,
        /// Tolerance of a number, as a percentage of the value.
        #[table_model(database_default)]
        tolerance_percentage: Option<f64>,
        /// Whether a number or an integer outside its bounds is refused or
        /// flagged.
        #[table_model(database_default)]
        #[infallible]
        range_enforcement_id: Option<String>,
        /// Number proposed when none is given.
        #[table_model(database_default)]
        #[infallible]
        default_float: Option<f64>,
        /// Least integer admitted.
        #[table_model(database_default)]
        #[infallible]
        minimum_integer: Option<i64>,
        /// Greatest integer admitted.
        #[table_model(database_default)]
        #[infallible]
        maximum_integer: Option<i64>,
        /// Integer proposed when none is given.
        #[table_model(database_default)]
        #[infallible]
        default_integer: Option<i64>,
        /// Boolean proposed when none is given.
        #[table_model(database_default)]
        #[infallible]
        default_boolean: Option<bool>,
        /// Greatest number of characters of a text.
        #[table_model(database_default)]
        maximum_length: Option<i32>,
        /// Text proposed when none is given.
        #[table_model(database_default)]
        default_text: Option<String>,
        /// Whether an instant is compared with the clock of the server.
        #[table_model(database_default)]
        #[infallible]
        clock_checked: Option<bool>,
        /// Namespace of `asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Model an asset, a model or a collection of assets belongs to.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `asset_model_organization_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto organization owning the row named by `asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_organization_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `typing_declaration_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        typing_declaration_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Declaration of a model whose value is the model of this asset.
        #[table_model(database_default)]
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
        #[table_model(database_default)]
        #[infallible]
        role_id: Option<String>,
        /// Whether this declaration names an asset model.
        #[table_model(generated)]
        has_asset_model: bool,
        /// Whether this declaration names a role.
        #[table_model(generated)]
        has_role: bool,
        /// Whether an asset must be named.
        #[table_model(database_default)]
        #[infallible]
        requires_asset: Option<bool>,
        /// Namespace of `placed_into_declaration_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_declaration_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Declaration of the asset this asset is placed into.
        #[table_model(database_default)]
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
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_declaration_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Declaration of the asset this asset is retrieved from.
        #[table_model(database_default)]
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
        #[table_model(database_default)]
        #[infallible]
        minimum_count: Option<i32>,
        /// Most assets a collection holds.
        #[table_model(database_default)]
        #[infallible]
        maximum_count: Option<i32>,
        /// Whether a collection with fewer assets than `minimum_count` fails
        /// its step.
        #[table_model(database_default)]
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::organization_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::ucum_code,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::asset_model_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::asset_model_organization_namespace_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::asset_model_organization_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::typing_declaration_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::placed_into_declaration_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::placed_into_declaration_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::retrieved_from_declaration_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::retrieved_from_declaration_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::unit,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::minimum_float,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_float,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::tolerance_percentage,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_float,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            )
                && !(((value_kind_id.as_str() == "number") && (*minimum_float).is_some()
                    && (*maximum_float).is_some())
                    || ((value_kind_id.as_str() != "number")
                        && (*minimum_float).is_none() && (*maximum_float).is_none()
                        && quantity_kind_id.as_deref().is_none()
                        && unit.as_deref().is_none() && (*tolerance_percentage).is_none()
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_float,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_float,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_float,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_integer,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_integer,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            )
                && !(((value_kind_id.as_str() == "integer")
                    && (*minimum_integer).is_some() && (*maximum_integer).is_some())
                    || ((value_kind_id.as_str() != "integer")
                        && (*minimum_integer).is_none() && (*maximum_integer).is_none()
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_integer,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_integer,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_integer,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_text,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            )
                && !(((*storage_id == ::aps_public_value_storage::ValueStorage::Text)
                    && (value_kind_id.as_str() != "choice")
                    && (value_kind_id.as_str() != "molecular_formula")
                    && (*maximum_length).is_some()
                    && ((value_kind_id.as_str() != "json")
                        || default_text.as_deref().is_none()))
                    || (((*storage_id != ::aps_public_value_storage::ValueStorage::Text)
                        || (value_kind_id.as_str() == "choice")
                        || (value_kind_id.as_str() == "molecular_formula"))
                        && (*maximum_length).is_none()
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::default_text,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::typing_declaration_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            )
                && !(((*table_name_id
                    == ::aps_public_table_kind::TableKind::CatalogFunctionParameters)
                    && (*asset_model_id).is_none() && (*typing_declaration_id).is_none())
                    || ((*table_name_id
                        != ::aps_public_table_kind::TableKind::CatalogFunctionParameters)
                        && (((value_kind_id.as_str() == "asset")
                            && ((*asset_model_id).is_none()
                                != (*typing_declaration_id).is_none()))
                            || (((value_kind_id.as_str() == "asset_model")
                                || (value_kind_id.as_str() == "asset_collection"))
                                && (*asset_model_id).is_some()
                                && (*typing_declaration_id).is_none())
                            || ((value_kind_id.as_str() != "asset")
                                && (value_kind_id.as_str() != "asset_model")
                                && (value_kind_id.as_str() != "asset_collection")
                                && (*asset_model_id).is_none()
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::requires_asset,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_count,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::shortfall_fails,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            )
                && (match (
                    match (
                        match (
                            Some(
                                (value_kind_id.as_str() == "asset_collection")
                                    && (*minimum_count).is_some() && (*maximum_count).is_some()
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
                        (value_kind_id.as_str() != "asset_collection")
                            && (*minimum_count).is_none() && (*maximum_count).is_none()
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::maximum_float,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::range_enforcement_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::unit,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
        ::aps_value_kinds::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_value_kinds::quantity_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_value_kinds::range_enforcements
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
        ::aps_value_kinds::value_kinds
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
