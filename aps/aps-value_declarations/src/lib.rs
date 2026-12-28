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
            (
                declaration_namespace_id,
                declaration_id,
                declaration_value_kind_id,
                declaration_storage_id,
                resource_namespace_id,
                resource_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::value_kind_id,
                ::aps_value_declarations::value_declarations::storage_id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                declaration_namespace_id,
                declaration_id,
                resource_namespace_id,
                resource_id,
                organization_namespace_id,
                organization_id,
                archived
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id,
                ::aps_value_declarations::value_declarations::archived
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
        declaration_choices::declaration_namespace_id,
        declaration_choices::declaration_id,
        declaration_choices::choice,
        declaration_choices::resource_namespace_id,
        declaration_choices::resource_id,
        declaration_choices::organization_namespace_id,
        declaration_choices::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        declaration_choices::declaration_namespace_id,
        declaration_choices::declaration_id,
        declaration_choices::position,
        declaration_choices::resource_namespace_id,
        declaration_choices::resource_id,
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
            DeclarationChoiceKey { namespace_id: self.namespace_id, id: self.id }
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        declaration_choices,
        ::aps_value_declarations::value_declarations
    );
}
pub use declaration_choices_model::*;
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
pub mod procedure_origin_deviations_model {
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
    /// Why a run goes without an origin its template requires, for every
    /// recorder or, under `hidden`, for one person.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = person_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                procedure_namespace_id,
                procedure_id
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
            (requirement_namespace_id, requirement_id),
            (
                ::aps_value_declarations::procedure_template_origin_requirements::namespace_id,
                ::aps_value_declarations::procedure_template_origin_requirements::id
            )
        )
    )]
    #[table_model(foreign_key((person_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_origin_deviations)]
    pub struct ProcedureOriginDeviation {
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
        /// connetto organization owning the run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Run deviating.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_namespace_id: ::rosetta_uuid::Uuid,
        /// Origin requirement the run deviates from.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_id: ::rosetta_uuid::Uuid,
        /// connetto user the deviation is for under `hidden`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        person_id: Option<::rosetta_uuid::Uuid>,
        /// Why the run deviates, absent for a guideline blinding.
        reason: Option<String>,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_origin_deviations::procedure_namespace_id,
        procedure_origin_deviations::procedure_id,
        procedure_origin_deviations::requirement_namespace_id,
        procedure_origin_deviations::requirement_id,
        procedure_origin_deviations::person_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_origin_deviations::reason>
        for <procedure_origin_deviations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_origin_deviations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_origin_deviations::reason::NAME,
                    ),
                );
            }
            if reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_origin_deviations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_origin_deviations::reason::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureOriginDeviation {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureOriginDeviationKey {
            ProcedureOriginDeviationKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_template_origin_requirements` row
        /// that foreign key `procedure_origin_deviations
        /// (requirement_namespace_id, requirement_id) REFERENCES
        /// procedure_template_origin_requirements (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn requirement_key(
            &self,
        ) -> ::aps_value_declarations::ProcedureTemplateOriginRequirementKey {
            ::aps_value_declarations::ProcedureTemplateOriginRequirementKey {
                namespace_id: self.requirement_namespace_id,
                id: self.requirement_id,
            }
        }
    }
    /// The primary key of a row of `procedure_origin_deviations`.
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
    pub struct ProcedureOriginDeviationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_origin_deviations` row from one key
    /// on its builder.
    pub trait SetProcedureOriginDeviationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureOriginDeviationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureOriginDeviationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureOriginDeviationKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_origin_deviations::table>
            + ::diesel_builders::SetColumn<procedure_origin_deviations::namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_deviations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureOriginDeviationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_origin_deviations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_origin_deviations::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_origin_deviations` row
    /// from one key on its builder.
    pub trait TrySetProcedureOriginDeviationKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureOriginDeviationKey,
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
            key: ProcedureOriginDeviationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureOriginDeviationKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_origin_deviations::table>
            + ::diesel_builders::TrySetColumn<procedure_origin_deviations::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_origin_deviations::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_origin_deviations::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_origin_deviations::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureOriginDeviationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_origin_deviations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_origin_deviations::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureOriginDeviationKey>
        for (procedure_origin_deviations::namespace_id, procedure_origin_deviations::id)
    {
        type Output = <(
            procedure_origin_deviations::namespace_id,
            procedure_origin_deviations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureOriginDeviationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `requirement_namespace_id, requirement_id` columns of a
    /// `procedure_origin_deviations` row from one key on its builder.
    pub trait SetProcedureOriginDeviationRequirementKey: Sized {
        /// Sets `requirement_namespace_id`, `requirement_id` from `key`.
        fn requirement_key_ref(
            &mut self,
            key: ::aps_value_declarations::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self;
        /// Sets `requirement_namespace_id`, `requirement_id` from `key`.
        #[inline]
        #[must_use]
        fn requirement_key(
            mut self,
            key: ::aps_value_declarations::ProcedureTemplateOriginRequirementKey,
        ) -> Self {
            self.requirement_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureOriginDeviationRequirementKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_origin_deviations::requirement_namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_deviations::requirement_id>,
    {
        #[inline]
        fn requirement_key_ref(
            &mut self,
            key: ::aps_value_declarations::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_origin_deviations::requirement_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_origin_deviations::requirement_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `requirement_namespace_id, requirement_id` columns
    /// of a `procedure_origin_deviations` row from one key on its builder.
    pub trait TrySetProcedureOriginDeviationRequirementKey: Sized {
        /// Checks and sets `requirement_namespace_id`, `requirement_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_requirement_key_ref(
            &mut self,
            key: ::aps_value_declarations::ProcedureTemplateOriginRequirementKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `requirement_namespace_id`, `requirement_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_requirement_key(
            mut self,
            key: ::aps_value_declarations::ProcedureTemplateOriginRequirementKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_requirement_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureOriginDeviationRequirementKey for T
    where
        T: ::diesel_builders::TrySetColumn<procedure_origin_deviations::requirement_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_origin_deviations::requirement_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_origin_deviations::requirement_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_origin_deviations::requirement_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_requirement_key_ref(
            &mut self,
            key: ::aps_value_declarations::ProcedureTemplateOriginRequirementKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_origin_deviations::requirement_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_origin_deviations::requirement_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_deviations,
        ::aps_value_declarations::procedure_template_origin_requirements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_deviations,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_deviations,
        ::aps_users::users
    );
}
pub use procedure_origin_deviations_model::*;
pub mod procedure_origin_flags_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// A run flagged by the server for an origin requirement it misses, for
    /// every recorder or, under `hidden`, for one person.
    #[diesel(belongs_to(aps_users::User, foreign_key = person_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                procedure_namespace_id,
                procedure_id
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
            (requirement_namespace_id, requirement_id),
            (
                ::aps_value_declarations::procedure_template_origin_requirements::namespace_id,
                ::aps_value_declarations::procedure_template_origin_requirements::id
            )
        )
    )]
    #[table_model(foreign_key((person_id), (::aps_users::users::id)))]
    #[diesel(table_name = procedure_origin_flags)]
    pub struct ProcedureOriginFlag {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the flag.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the run.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Run flagged.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `requirement_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_namespace_id: ::rosetta_uuid::Uuid,
        /// Origin requirement the run misses.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        requirement_id: ::rosetta_uuid::Uuid,
        /// connetto user the flag is for under `hidden`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        person_id: Option<::rosetta_uuid::Uuid>,
        /// When the server flagged the run.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        flagged_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_origin_flags::procedure_namespace_id,
        procedure_origin_flags::procedure_id,
        procedure_origin_flags::requirement_namespace_id,
        procedure_origin_flags::requirement_id,
        procedure_origin_flags::person_id
    );
    impl ProcedureOriginFlag {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureOriginFlagKey {
            ProcedureOriginFlagKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_template_origin_requirements` row
        /// that foreign key `procedure_origin_flags (requirement_namespace_id,
        /// requirement_id) REFERENCES procedure_template_origin_requirements
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn requirement_key(
            &self,
        ) -> ::aps_value_declarations::ProcedureTemplateOriginRequirementKey {
            ::aps_value_declarations::ProcedureTemplateOriginRequirementKey {
                namespace_id: self.requirement_namespace_id,
                id: self.requirement_id,
            }
        }
    }
    /// The primary key of a row of `procedure_origin_flags`.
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
    pub struct ProcedureOriginFlagKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_origin_flags` row from one key on
    /// its builder.
    pub trait SetProcedureOriginFlagKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureOriginFlagKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureOriginFlagKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureOriginFlagKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_origin_flags::table>
            + ::diesel_builders::SetColumn<procedure_origin_flags::namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_flags::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureOriginFlagKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_origin_flags::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_origin_flags::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureOriginFlagKey>
        for (procedure_origin_flags::namespace_id, procedure_origin_flags::id)
    {
        type Output = <(
            procedure_origin_flags::namespace_id,
            procedure_origin_flags::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureOriginFlagKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `requirement_namespace_id, requirement_id` columns of a
    /// `procedure_origin_flags` row from one key on its builder.
    pub trait SetProcedureOriginFlagRequirementKey: Sized {
        /// Sets `requirement_namespace_id`, `requirement_id` from `key`.
        fn requirement_key_ref(
            &mut self,
            key: ::aps_value_declarations::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self;
        /// Sets `requirement_namespace_id`, `requirement_id` from `key`.
        #[inline]
        #[must_use]
        fn requirement_key(
            mut self,
            key: ::aps_value_declarations::ProcedureTemplateOriginRequirementKey,
        ) -> Self {
            self.requirement_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureOriginFlagRequirementKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_origin_flags::requirement_namespace_id>
            + ::diesel_builders::SetColumn<procedure_origin_flags::requirement_id>,
    {
        #[inline]
        fn requirement_key_ref(
            &mut self,
            key: ::aps_value_declarations::ProcedureTemplateOriginRequirementKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_origin_flags::requirement_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_origin_flags::requirement_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_flags,
        ::aps_value_declarations::procedure_template_origin_requirements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_origin_flags,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_origin_flags, ::aps_users::users);
}
pub use procedure_origin_flags_model::*;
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
            (
                derived_variable_namespace_id,
                derived_variable_id,
                resource_namespace_id,
                resource_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::procedure_template_derived_variables::variable_namespace_id,
                ::aps_value_declarations::procedure_template_derived_variables::variable_id,
                ::aps_value_declarations::procedure_template_derived_variables::resource_namespace_id,
                ::aps_value_declarations::procedure_template_derived_variables::resource_id,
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
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                argument_variable_namespace_id,
                argument_variable_id,
                resource_namespace_id,
                resource_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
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
            ProcedureTemplateDerivedArgumentKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_template_derived_variables` row
        /// that foreign key `procedure_template_derived_arguments
        /// (derived_variable_namespace_id, derived_variable_id,
        /// resource_namespace_id, resource_id, organization_namespace_id,
        /// organization_id) REFERENCES procedure_template_derived_variables
        /// (variable_namespace_id, variable_id, resource_namespace_id,
        /// resource_id, organization_namespace_id, organization_id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn procedure_template_derived_variable_key(
            &self,
        ) -> ::aps_value_declarations::ProcedureTemplateDerivedVariableKey {
            ::aps_value_declarations::ProcedureTemplateDerivedVariableKey {
                variable_namespace_id: self.derived_variable_namespace_id,
                variable_id: self.derived_variable_id,
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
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
    /// Sets the `derived_variable_namespace_id, derived_variable_id,
    /// resource_namespace_id, resource_id, organization_namespace_id,
    /// organization_id` columns of a `procedure_template_derived_arguments` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateDerivedArgumentProcedureTemplateDerivedVariableKey:
        Sized
    {
        /// Sets `derived_variable_namespace_id`, `derived_variable_id`,
        /// `resource_namespace_id`, `resource_id`, `organization_namespace_id`,
        /// `organization_id` from `key`.
        fn procedure_template_derived_variable_key_ref(
            &mut self,
            key: ::aps_value_declarations::ProcedureTemplateDerivedVariableKey,
        ) -> &mut Self;
        /// Sets `derived_variable_namespace_id`, `derived_variable_id`,
        /// `resource_namespace_id`, `resource_id`, `organization_namespace_id`,
        /// `organization_id` from `key`.
        #[inline]
        #[must_use]
        fn procedure_template_derived_variable_key(
            mut self,
            key: ::aps_value_declarations::ProcedureTemplateDerivedVariableKey,
        ) -> Self {
            self.procedure_template_derived_variable_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateDerivedArgumentProcedureTemplateDerivedVariableKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_derived_arguments::derived_variable_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_derived_arguments::derived_variable_id>
            + ::diesel_builders::SetColumn<
                procedure_template_derived_arguments::resource_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_derived_arguments::resource_id>
            + ::diesel_builders::SetColumn<
                procedure_template_derived_arguments::organization_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_derived_arguments::organization_id>,
    {
        #[inline]
        fn procedure_template_derived_variable_key_ref(
            &mut self,
            key: ::aps_value_declarations::ProcedureTemplateDerivedVariableKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_derived_arguments::derived_variable_namespace_id,
            >::set_column(self, key.variable_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_arguments::derived_variable_id,
            >::set_column(self, key.variable_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_arguments::resource_namespace_id,
            >::set_column(self, key.resource_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_arguments::resource_id,
            >::set_column(self, key.resource_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_arguments::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_arguments::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_arguments,
        ::aps_value_declarations::procedure_template_derived_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_arguments,
        ::aps_value_declarations::procedure_templates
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
    #[diesel(primary_key(
        variable_namespace_id,
        variable_id,
        resource_namespace_id,
        resource_id,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(
        foreign_key(
            (
                variable_namespace_id,
                variable_id,
                resource_namespace_id,
                resource_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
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
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (catalog_function_id),
            (::aps_value_declarations::catalog_functions::id)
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
                organization_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id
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
        procedure_template_derived_variables::instructs_variable_id,
        procedure_template_derived_variables::resource_namespace_id,
        procedure_template_derived_variables::resource_id,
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
                variable_namespace_id: self.variable_namespace_id,
                variable_id: self.variable_id,
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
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
        /// The `resource_namespace_id` column of the key.
        pub resource_namespace_id: ::rosetta_uuid::Uuid,
        /// The `resource_id` column of the key.
        pub resource_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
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
            > + ::diesel_builders::SetColumn<procedure_template_derived_variables::variable_id>
            + ::diesel_builders::SetColumn<
                procedure_template_derived_variables::resource_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_derived_variables::resource_id>
            + ::diesel_builders::SetColumn<
                procedure_template_derived_variables::organization_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_derived_variables::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateDerivedVariableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::variable_namespace_id,
            >::set_column(self, key.variable_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::variable_id,
            >::set_column(self, key.variable_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::resource_namespace_id,
            >::set_column(self, key.resource_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::resource_id,
            >::set_column(self, key.resource_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_derived_variables::organization_id,
            >::set_column(self, key.organization_id);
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
            > + ::diesel_builders::TrySetColumn<procedure_template_derived_variables::variable_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_derived_variables::resource_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_derived_variables::resource_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_derived_variables::organization_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_derived_variables::organization_id>,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_derived_variables::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_derived_variables::organization_id,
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
            ::diesel_builders::TrySetColumn::<
                procedure_template_derived_variables::resource_namespace_id,
            >::try_set_column(self, key.resource_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_derived_variables::resource_id,
            >::try_set_column(self, key.resource_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_derived_variables::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_derived_variables::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateDerivedVariableKey>
        for (
            procedure_template_derived_variables::variable_namespace_id,
            procedure_template_derived_variables::variable_id,
            procedure_template_derived_variables::resource_namespace_id,
            procedure_template_derived_variables::resource_id,
            procedure_template_derived_variables::organization_namespace_id,
            procedure_template_derived_variables::organization_id,
        )
    {
        type Output = <(
            procedure_template_derived_variables::variable_namespace_id,
            procedure_template_derived_variables::variable_id,
            procedure_template_derived_variables::resource_namespace_id,
            procedure_template_derived_variables::resource_id,
            procedure_template_derived_variables::organization_namespace_id,
            procedure_template_derived_variables::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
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
                    key.variable_namespace_id,
                    key.variable_id,
                    key.resource_namespace_id,
                    key.resource_id,
                    key.organization_namespace_id,
                    key.organization_id,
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
        ::aps_value_declarations::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_template_derived_variables_model::*;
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
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::procedure_templates::namespace_id,
                ::aps_value_declarations::procedure_templates::id,
                ::aps_value_declarations::procedure_templates::organization_namespace_id,
                ::aps_value_declarations::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                input_variable_namespace_id,
                input_variable_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id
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
        ::aps_value_declarations::procedure_templates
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
pub mod procedure_template_states_model {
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
    /// Lifecycle of a procedure template. Only a `draft` changes, a `published`
    /// template may be executed and a `deprecated` one is kept for history.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = procedure_template_states)]
    pub struct ProcedureTemplateState {
        /// State name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_states::id>
        for <procedure_template_states::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_states::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_states::id::NAME,
                    ),
                );
            }
            if id.chars().count() > 63usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_states::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_states::id::NAME,
                        63usize,
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use procedure_template_states_model::*;
pub mod procedure_templates_model {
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
    /// A procedure template is the blueprint of a procedure. It declares the
    /// slots its assets fill, and, when composite, the steps it runs as other
    /// templates. Only a `draft` changes. Publishing freezes it, and a new
    /// version is a new draft naming the published one as
    /// `previous_version_id`.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_resources::TableName, foreign_key = table_name_id))]
    #[diesel(
        belongs_to(
            aps_value_declarations::ProcedureTemplateState,
            foreign_key = state_id
        )
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key(
            (state_id),
            (::aps_value_declarations::procedure_template_states::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                previous_version_namespace_id,
                previous_version_id,
                project_namespace_id,
                project_id,
                name,
                previous_version,
                organization_namespace_id,
                organization_id
            ),
            (
                procedure_templates::namespace_id,
                procedure_templates::id,
                procedure_templates::project_namespace_id,
                procedure_templates::project_id,
                procedure_templates::name,
                procedure_templates::version,
                procedure_templates::organization_namespace_id,
                procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                previous_version_namespace_id,
                previous_version_id,
                previous_version_archived,
                organization_namespace_id,
                organization_id
            ),
            (
                procedure_templates::namespace_id,
                procedure_templates::id,
                procedure_templates::archived,
                procedure_templates::organization_namespace_id,
                procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                first_version_namespace_id,
                first_version_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedure_templates::namespace_id,
                procedure_templates::id,
                procedure_templates::organization_namespace_id,
                procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = procedure_templates)]
    pub struct ProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the connetto `resource` of kind `'ownable'` this
        /// template extends.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::resources::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row.
        #[same_as(aps_resources::resources::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `project_id`.
        #[same_as(aps_resources::resources::parent_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto project holding the template.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Most concrete APS table holding this template.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Name shared by every version of the template, unique per version
        /// within the project.
        name: String,
        /// Free-text description of what the procedure achieves.
        description: Option<String>,
        /// Instruction a person follows to perform the procedure.
        instruction: Option<String>,
        /// Lifecycle state, `draft`, `published` or `deprecated`.
        #[table_model(database_default)]
        #[infallible]
        state_id: String,
        /// Whether this template has been published.
        #[table_model(generated)]
        is_published: bool,
        /// Version number, one more than the previous version's.
        #[table_model(database_default)]
        version: i32,
        /// Namespace of `previous_version_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        previous_version_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Published version this draft revises, absent on the first version.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        previous_version_id: Option<::rosetta_uuid::Uuid>,
        /// Version number of `previous_version_id`.
        #[infallible]
        previous_version: Option<i32>,
        /// Namespace of `first_version_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        first_version_namespace_id: ::rosetta_uuid::Uuid,
        /// First version of the template, the template itself on a first
        /// version.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        first_version_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::resources::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Resource kind fixed to `'ownable'`.
        #[same_as(aps_resources::resources::kind)]
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        /// Archive state of the row named by `previous_version_id`.
        #[table_model(database_default)]
        #[infallible]
        previous_version_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_templates::namespace_id,
        procedure_templates::id,
        procedure_templates::organization_namespace_id,
        procedure_templates::organization_id,
        procedure_templates::is_published
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_templates::namespace_id,
        procedure_templates::id,
        procedure_templates::archived,
        procedure_templates::organization_namespace_id,
        procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_templates::project_namespace_id,
        procedure_templates::project_id,
        procedure_templates::name,
        procedure_templates::version,
        procedure_templates::organization_namespace_id,
        procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_templates::namespace_id,
        procedure_templates::id,
        procedure_templates::organization_namespace_id,
        procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_templates::namespace_id,
        procedure_templates::id,
        procedure_templates::project_namespace_id,
        procedure_templates::project_id,
        procedure_templates::name,
        procedure_templates::version,
        procedure_templates::organization_namespace_id,
        procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_templates::namespace_id,
        procedure_templates::id,
        procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<procedure_templates::name>
        for <procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::name::NAME,
                ));
            }
            if name.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::name::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_templates::description>
        for <procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::description::NAME,
                ));
            }
            if description.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::description::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_templates::instruction>
        for <procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(instruction: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if instruction.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::instruction::NAME,
                ));
            }
            if instruction.chars().count() > 65536usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::instruction::NAME,
                    65536usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_templates::version>
        for <procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(version: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if version <= &0i32 {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_templates::version::NAME,
                    0f64,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_templates::kind>
        for <procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedure_templates::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_templates::table>
        for <procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(previous_version_namespace_id), Some(previous_version_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_templates::previous_version_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_templates::previous_version_id,
                    >>::may_get_column_ref(self),
                )
                && (*previous_version_namespace_id).is_none() != (*previous_version_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_templates::previous_version_namespace_id::NAME,
                        crate::procedure_templates::previous_version_id::NAME,
                    ],
                    "(previous_version_namespace_id IS NULL) = (previous_version_id IS NULL)",
                ));
            }
            if let (Some(version), Some(previous_version_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::version,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::previous_version_id,
                >>::may_get_column_ref(self),
            ) && (*previous_version_id).is_none() != (*version == 1i32)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_templates::previous_version_id::NAME,
                            crate::procedure_templates::version::NAME,
                        ],
                        "(previous_version_id IS NULL) = (version = 1)",
                    ),
                );
            }
            if let (Some(previous_version_id), Some(previous_version)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_templates::previous_version_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_templates::previous_version,
                    >>::may_get_column_ref(self),
                )
                && (*previous_version_id).is_none() != (*previous_version).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_templates::previous_version_id::NAME,
                        crate::procedure_templates::previous_version::NAME,
                    ],
                    "(previous_version_id IS NULL) = (previous_version IS NULL)",
                ));
            }
            if let (Some(version), Some(previous_version)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::version,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::previous_version,
                >>::may_get_column_ref(self),
            )
                && Some(*version)
                    .zip(
                        (*previous_version)
                            .zip(Some(1i32))
                            .map(|(left, right)| left + right),
                    )
                    .map(|(left, right)| left == right) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_templates::version::NAME,
                            crate::procedure_templates::previous_version::NAME,
                        ],
                        "version = (previous_version + 1)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for ProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for ProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateKey {
            ProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_templates`.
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
    pub struct ProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_templates` row from one key on its
    /// builder.
    pub trait SetProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_templates::table>
            + ::diesel_builders::SetColumn<procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_templates::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_templates` row from one
    /// key on its builder.
    pub trait TrySetProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateKey,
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
            key: ProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_templates::table>
            + ::diesel_builders::TrySetColumn<procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_templates::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_templates::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::resources::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<procedure_templates::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateKey>
        for (procedure_templates::namespace_id, procedure_templates::id)
    {
        type Output = <(
            procedure_templates::namespace_id,
            procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_templates,
        ::aps_value_declarations::procedure_template_states
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_templates,
        ::aps_resources::table_names
    );
}
pub use procedure_templates_model::*;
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
pub mod slot_roles_model {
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
    /// How a procedure treats the asset bound to a slot. `input` exists before
    /// and after, `consumed` ceases to exist, `produced` is created by the
    /// procedure, `intermediate` is created and used up by steps of the
    /// procedure, and `instrument` performs it without entering the lineage of
    /// what is produced.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = slot_roles)]
    pub struct SlotRole {
        /// Role name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<slot_roles::id>
        for <slot_roles::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::slot_roles::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::slot_roles::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::slot_roles::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::slot_roles::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use slot_roles_model::*;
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
        belongs_to(
            aps_value_declarations::RangeEnforcement,
            foreign_key = range_enforcement_id
        )
    )]
    #[diesel(belongs_to(aps_value_declarations::SlotRole, foreign_key = role_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                resource_namespace_id,
                resource_id,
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
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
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
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::archived,
                ::aps_resources::asset_models::organization_namespace_id,
                ::aps_resources::asset_models::organization_id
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
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::organization_namespace_id,
                ::aps_resources::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                typing_declaration_namespace_id,
                typing_declaration_id,
                typing_declaration_value_kind_id,
                typing_declaration_storage_id,
                resource_namespace_id,
                resource_id,
                organization_namespace_id,
                organization_id
            ),
            (
                value_declarations::namespace_id,
                value_declarations::id,
                value_declarations::value_kind_id,
                value_declarations::storage_id,
                value_declarations::resource_namespace_id,
                value_declarations::resource_id,
                value_declarations::organization_namespace_id,
                value_declarations::organization_id
            )
        )
    )]
    #[table_model(foreign_key((role_id), (::aps_value_declarations::slot_roles::id)))]
    #[table_model(
        foreign_key(
            (
                placed_into_declaration_namespace_id,
                placed_into_declaration_id,
                placed_into_declaration_archived
            ),
            (
                value_declarations::namespace_id,
                value_declarations::id,
                value_declarations::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                placed_into_declaration_namespace_id,
                placed_into_declaration_id,
                placed_into_declaration_value_kind_id,
                placed_into_declaration_storage_id,
                placed_into_resource_namespace_id,
                placed_into_resource_id,
                placed_into_organization_namespace_id,
                placed_into_organization_id
            ),
            (
                value_declarations::namespace_id,
                value_declarations::id,
                value_declarations::value_kind_id,
                value_declarations::storage_id,
                value_declarations::resource_namespace_id,
                value_declarations::resource_id,
                value_declarations::organization_namespace_id,
                value_declarations::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_from_declaration_namespace_id,
                retrieved_from_declaration_id,
                retrieved_from_declaration_archived
            ),
            (
                value_declarations::namespace_id,
                value_declarations::id,
                value_declarations::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_from_declaration_namespace_id,
                retrieved_from_declaration_id,
                retrieved_from_declaration_value_kind_id,
                retrieved_from_declaration_storage_id,
                retrieved_from_resource_namespace_id,
                retrieved_from_resource_id,
                retrieved_from_organization_namespace_id,
                retrieved_from_organization_id
            ),
            (
                value_declarations::namespace_id,
                value_declarations::id,
                value_declarations::value_kind_id,
                value_declarations::storage_id,
                value_declarations::resource_namespace_id,
                value_declarations::resource_id,
                value_declarations::organization_namespace_id,
                value_declarations::organization_id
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
        /// Resource kind of the owner, fixed to `'ownable'` even for a catalog
        /// function parameter, which has no owner.
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        owner_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Archive state copied from `resource_id`, always false for a catalog
        /// function parameter.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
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
        /// Archive state of the row named by `placed_into_declaration_id`.
        #[table_model(database_default)]
        #[infallible]
        placed_into_declaration_archived: bool,
        /// Archive state of the row named by `retrieved_from_declaration_id`.
        #[table_model(database_default)]
        #[infallible]
        retrieved_from_declaration_archived: bool,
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
        /// Namespace of the owner when a holder is named.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_resource_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Owner required of the holder.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_resource_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of the organization when a holder is named.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Organization required of the holder.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_organization_id: Option<::rosetta_uuid::Uuid>,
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
        /// Namespace of the owner when a source holder is named.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_resource_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Owner required of the source holder.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_resource_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of the organization when a source holder is named.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Organization required of the source holder.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_organization_id: Option<::rosetta_uuid::Uuid>,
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
        value_declarations::archived
    );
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
        value_declarations::resource_namespace_id,
        value_declarations::resource_id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::resource_namespace_id,
        value_declarations::resource_id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::archived
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::value_kind_id,
        value_declarations::storage_id,
        value_declarations::resource_namespace_id,
        value_declarations::resource_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::value_kind_id,
        value_declarations::storage_id,
        value_declarations::resource_namespace_id,
        value_declarations::resource_id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::resource_namespace_id,
        value_declarations::resource_id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::has_asset_model,
        value_declarations::has_role
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::resource_namespace_id,
        value_declarations::resource_id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::asset_model_namespace_id,
        value_declarations::asset_model_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::resource_namespace_id,
        value_declarations::resource_id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::value_kind_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::resource_namespace_id,
        value_declarations::resource_id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::asset_model_namespace_id,
        value_declarations::asset_model_id,
        value_declarations::asset_model_organization_namespace_id,
        value_declarations::asset_model_organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::resource_namespace_id,
        value_declarations::resource_id,
        value_declarations::organization_namespace_id,
        value_declarations::organization_id,
        value_declarations::role_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::role_id
    );
    ::diesel_builders::prelude::unique_index!(
        value_declarations::namespace_id,
        value_declarations::id,
        value_declarations::maximum_length
    );
    ::diesel_builders::prelude::unique_index!(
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
            if let (Some(resource_id), Some(archived)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::resource_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::archived,
                >>::may_get_column_ref(self),
            ) && !((*resource_id).is_some() || !*archived)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::resource_id::NAME,
                            crate::value_declarations::archived::NAME,
                        ],
                        "(resource_id IS NOT NULL) OR (NOT archived)",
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
            if let (Some(resource_id), Some(placed_into_declaration_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::resource_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::placed_into_declaration_id,
                >>::may_get_column_ref(self),
            ) && !((*placed_into_declaration_id).is_none() || (*resource_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::placed_into_declaration_id::NAME,
                            crate::value_declarations::resource_id::NAME,
                        ],
                        "(placed_into_declaration_id IS NULL) OR (resource_id IS NOT NULL)",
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
            if let (Some(resource_id), Some(retrieved_from_declaration_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::resource_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::retrieved_from_declaration_id,
                >>::may_get_column_ref(self),
            )
                && !((*retrieved_from_declaration_id).is_none()
                    || (*resource_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::retrieved_from_declaration_id::NAME,
                            crate::value_declarations::resource_id::NAME,
                        ],
                        "(retrieved_from_declaration_id IS NULL) OR (resource_id IS NOT NULL)",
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
            if let (Some(resource_id), Some(table_name_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::resource_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    value_declarations::table_name_id,
                >>::may_get_column_ref(self),
            )
                && (*table_name_id
                    == ::aps_public_table_kind::TableKind::CatalogFunctionParameters)
                    != (*resource_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::value_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::value_declarations::table_name_id::NAME,
                            crate::value_declarations::resource_id::NAME,
                        ],
                        "(table_name_id = 'catalog_function_parameters'::table_kind) = (resource_id IS NULL)",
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
            ValueDeclarationKey { namespace_id: self.namespace_id, id: self.id }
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
        ::aps_value_declarations::slot_roles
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
