#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_values;
pub mod procedure_value_corrections_model {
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
    /// A correction of a value a run recorded, naming the version it writes.
    #[table_model(error = ::validation_errors::ValidationError)]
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
            (
                procedure_namespace_id,
                procedure_id,
                variable_namespace_id,
                variable_id,
                iteration,
                version,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_values::procedure_values::procedure_namespace_id,
                ::aps_procedure_values::procedure_values::procedure_id,
                ::aps_procedure_values::procedure_values::variable_namespace_id,
                ::aps_procedure_values::procedure_values::variable_id,
                ::aps_procedure_values::procedure_values::iteration,
                ::aps_procedure_values::procedure_values::version,
                ::aps_procedure_values::procedure_values::organization_namespace_id,
                ::aps_procedure_values::procedure_values::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_value_corrections)]
    pub struct ProcedureValueCorrection {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the correction.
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
        /// Run whose value is corrected.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable whose value is corrected.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        /// Pass of the corrected value.
        #[table_model(database_default)]
        #[infallible]
        iteration: i64,
        /// Version the correction writes.
        version: i32,
        /// Why the value is corrected.
        reason: String,
        /// Whether evaluating a decision again on the corrected value changes
        /// its outcome.
        #[infallible]
        flips_decisions: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_value_corrections::procedure_namespace_id,
        procedure_value_corrections::procedure_id,
        procedure_value_corrections::variable_namespace_id,
        procedure_value_corrections::variable_id,
        procedure_value_corrections::iteration,
        procedure_value_corrections::version,
        procedure_value_corrections::organization_namespace_id,
        procedure_value_corrections::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_value_corrections::version>
        for <procedure_value_corrections::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(version: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if version <= &1i32 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::procedure_value_corrections::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_value_corrections::version::NAME,
                        1f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_value_corrections::reason>
        for <procedure_value_corrections::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_value_corrections::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_value_corrections::reason::NAME,
                    ),
                );
            }
            if reason.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_value_corrections::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_value_corrections::reason::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureValueCorrection {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureValueCorrectionKey {
            ProcedureValueCorrectionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_value_corrections`.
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
    pub struct ProcedureValueCorrectionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_value_corrections` row from one key
    /// on its builder.
    pub trait SetProcedureValueCorrectionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureValueCorrectionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureValueCorrectionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureValueCorrectionKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_value_corrections::table>
            + ::diesel_builders::SetColumn<procedure_value_corrections::namespace_id>
            + ::diesel_builders::SetColumn<procedure_value_corrections::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureValueCorrectionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_value_corrections::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_value_corrections::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureValueCorrectionKey>
        for (procedure_value_corrections::namespace_id, procedure_value_corrections::id)
    {
        type Output = <(
            procedure_value_corrections::namespace_id,
            procedure_value_corrections::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureValueCorrectionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_value_corrections,
        ::aps_procedure_values::procedure_values
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_value_corrections,
        ::aps_resources::resources
    );
}
pub use procedure_value_corrections_model::*;
pub mod procedure_values_model {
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
    /// A value a run records for a variable of its template, at a version.
    #[table_model(ancestors(aps_values::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = recorded_by_id))]
    #[diesel(primary_key(procedure_namespace_id, procedure_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                recorded_by_installation_namespace_id,
                recorded_by_installation_id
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
                procedure_namespace_id,
                procedure_id,
                procedure_template_namespace_id,
                procedure_template_id,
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
                procedure_template_namespace_id,
                procedure_template_id,
                variable_namespace_id,
                variable_id
            ),
            (
                ::aps_value_kinds::value_declarations::owner_namespace_id,
                ::aps_value_kinds::value_declarations::owner_id,
                ::aps_value_kinds::value_declarations::namespace_id,
                ::aps_value_kinds::value_declarations::id
            )
        )
    )]
    #[table_model(foreign_key((recorded_by_id), (::aps_users::users::id)))]
    #[table_model(default(
        aps_values::values::table_name_id,
        ::aps_public_table_kind::TableKind::ProcedureValues
    ))]
    #[diesel(table_name = procedure_values)]
    pub struct ProcedureValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `procedure_values`, the table of this row.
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
        /// connetto organization owning the run.
        #[same_as(aps_values::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Run recording the value, which owns it.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[same_as(aps_values::values::declaration_owner_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the run.
        #[same_as(aps_values::values::declaration_owner_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `variable_id`.
        #[same_as(aps_values::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the template of the run.
        #[same_as(aps_values::values::declaration_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        /// Pass of the repeated step a derived value covers, 1 for every other
        /// value.
        #[table_model(database_default)]
        iteration: i64,
        /// Version of the value within its pass, 1 for the first and one more
        /// for each correction.
        #[infallible]
        version: i32,
        /// connetto user who recorded the value.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        recorded_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `recorded_by_installation_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        recorded_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that recorded the value.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        recorded_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the server received the value.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        recorded_at: ::rosetta_utc::TimestampUTC,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_values::procedure_namespace_id,
        procedure_values::procedure_id,
        procedure_values::variable_namespace_id,
        procedure_values::variable_id,
        procedure_values::iteration,
        procedure_values::version,
        procedure_values::organization_namespace_id,
        procedure_values::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_values::iteration>
        for <procedure_values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(iteration: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if iteration < &1i64 {
                return Err(::validation_errors::ValidationError::greater_than_value(
                    <crate::procedure_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_values::iteration::NAME,
                    1f64,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_values::table>
        for <procedure_values::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(recorded_by_installation_namespace_id), Some(recorded_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_values::recorded_by_installation_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_values::recorded_by_installation_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            ) && (*recorded_by_installation_namespace_id).is_none()
                != (*recorded_by_installation_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_values::recorded_by_installation_namespace_id::NAME,
                        crate::procedure_values::recorded_by_installation_id::NAME,
                    ],
                    "(recorded_by_installation_namespace_id IS NULL) = (recorded_by_installation_id IS NULL)",
                ));
            }
            if let (Some(recorded_by_id), Some(recorded_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_values::recorded_by_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_values::recorded_by_installation_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
            ) && (*recorded_by_id).is_some() == (*recorded_by_installation_id).is_some()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_values::recorded_by_id::NAME,
                            crate::procedure_values::recorded_by_installation_id::NAME,
                        ],
                        "(recorded_by_id IS NOT NULL) <> (recorded_by_installation_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::resource_namespace_id> for ProcedureValue {
        fn get_column_ref(
            &self,
        ) -> &<procedure_values::procedure_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.procedure_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::resource_id> for ProcedureValue {
        fn get_column_ref(
            &self,
        ) -> &<procedure_values::procedure_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.procedure_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::namespace_id> for ProcedureValue {
        fn get_column_ref(
            &self,
        ) -> &<procedure_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::id> for ProcedureValue {
        fn get_column_ref(
            &self,
        ) -> &<procedure_values::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ProcedureValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureValueKey {
            ProcedureValueKey {
                procedure_namespace_id: self.procedure_namespace_id,
                procedure_id: self.procedure_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `procedure_values (procedure_template_namespace_id,
        /// procedure_template_id, variable_namespace_id, variable_id)
        /// REFERENCES value_declarations (owner_namespace_id, owner_id,
        /// namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn variable_key(&self) -> ::aps_value_kinds::ValueDeclarationKey {
            ::aps_value_kinds::ValueDeclarationKey {
                owner_namespace_id: self.procedure_template_namespace_id,
                owner_id: self.procedure_template_id,
                namespace_id: self.variable_namespace_id,
                id: self.variable_id,
            }
        }
    }
    /// The primary key of a row of `procedure_values`.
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
    pub struct ProcedureValueKey {
        /// The `procedure_namespace_id` column of the key.
        pub procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_id` column of the key.
        pub procedure_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_values` row from one key on its
    /// builder.
    pub trait SetProcedureValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_values::table>
            + ::diesel_builders::SetColumn<procedure_values::procedure_namespace_id>
            + ::diesel_builders::SetColumn<procedure_values::procedure_id>
            + ::diesel_builders::SetColumn<procedure_values::namespace_id>
            + ::diesel_builders::SetColumn<procedure_values::id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_id>
            + ::diesel_builders::SetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_values::procedure_namespace_id>::set_column(
                self,
                key.procedure_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_values::procedure_id>::set_column(
                self,
                key.procedure_id,
            );
            ::diesel_builders::SetColumn::<procedure_values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_values::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_values::values::resource_namespace_id>::set_column(
                self,
                key.procedure_namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::resource_id>::set_column(
                self,
                key.procedure_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::id>::set_column(self, key.id);
            self
        }
    }
    impl From<ProcedureValueKey> for ::aps_values::ValueKey {
        #[inline]
        fn from(key: ProcedureValueKey) -> Self {
            Self {
                resource_namespace_id: key.procedure_namespace_id,
                resource_id: key.procedure_id,
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureValueKey>
        for (
            procedure_values::procedure_namespace_id,
            procedure_values::procedure_id,
            procedure_values::namespace_id,
            procedure_values::id,
        )
    {
        type Output = <(
            procedure_values::procedure_namespace_id,
            procedure_values::procedure_id,
            procedure_values::namespace_id,
            procedure_values::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.procedure_namespace_id, key.procedure_id, key.namespace_id, key.id),
            )
        }
    }
    /// Sets the `procedure_template_namespace_id, procedure_template_id,
    /// variable_namespace_id, variable_id` columns of a `procedure_values` row
    /// from one key on its builder.
    pub trait SetProcedureValueVariableKey: Sized {
        /// Sets `procedure_template_namespace_id`, `procedure_template_id`,
        /// `variable_namespace_id`, `variable_id` from `key`.
        fn variable_key_ref(&mut self, key: ::aps_value_kinds::ValueDeclarationKey) -> &mut Self;
        /// Sets `procedure_template_namespace_id`, `procedure_template_id`,
        /// `variable_namespace_id`, `variable_id` from `key`.
        #[inline]
        #[must_use]
        fn variable_key(mut self, key: ::aps_value_kinds::ValueDeclarationKey) -> Self {
            self.variable_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureValueVariableKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_values::procedure_template_namespace_id>
            + ::diesel_builders::SetColumn<procedure_values::procedure_template_id>
            + ::diesel_builders::SetColumn<procedure_values::variable_namespace_id>
            + ::diesel_builders::SetColumn<procedure_values::variable_id>,
    {
        #[inline]
        fn variable_key_ref(&mut self, key: ::aps_value_kinds::ValueDeclarationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_values::procedure_template_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<procedure_values::procedure_template_id>::set_column(
                self,
                key.owner_id,
            );
            ::diesel_builders::SetColumn::<procedure_values::variable_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_values::variable_id>::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_values,
        ::aps_app_installations::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_values,
        ::aps_procedure_statuses::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_values, ::aps_users::users);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_values,
        ::aps_value_kinds::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_values, ::aps_values::values);
}
pub use procedure_values_model::*;
