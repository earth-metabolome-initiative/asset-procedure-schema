#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_templates;
pub mod procedure_template_rule_number_pairs_model {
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
    /// Two numbers a rule compares or adds, named once with the lesser name on
    /// the left.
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
                procedure_template_namespace_id,
                procedure_template_id,
                rule_namespace_id,
                rule_id,
                left_name,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_rule_reads::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_rule_reads::procedure_template_id,
                ::aps_procedure_templates::procedure_template_rule_reads::rule_namespace_id,
                ::aps_procedure_templates::procedure_template_rule_reads::rule_id,
                ::aps_procedure_templates::procedure_template_rule_reads::name,
                ::aps_procedure_templates::procedure_template_rule_reads::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_rule_reads::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                rule_namespace_id,
                rule_id,
                right_name,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_rule_reads::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_rule_reads::procedure_template_id,
                ::aps_procedure_templates::procedure_template_rule_reads::rule_namespace_id,
                ::aps_procedure_templates::procedure_template_rule_reads::rule_id,
                ::aps_procedure_templates::procedure_template_rule_reads::name,
                ::aps_procedure_templates::procedure_template_rule_reads::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_rule_reads::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_rule_number_pairs)]
    pub struct ProcedureTemplateRuleNumberPair {
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the rule, which owns the pair.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the pair.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template of the rule.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `rule_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_namespace_id: ::rosetta_uuid::Uuid,
        /// Rule comparing or adding the two numbers.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_id: ::rosetta_uuid::Uuid,
        /// Name of the first number.
        left_name: String,
        /// Name of the second number.
        right_name: String,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_rule_number_pairs::procedure_template_namespace_id,
        procedure_template_rule_number_pairs::procedure_template_id,
        procedure_template_rule_number_pairs::rule_namespace_id,
        procedure_template_rule_number_pairs::rule_id,
        procedure_template_rule_number_pairs::left_name,
        procedure_template_rule_number_pairs::organization_namespace_id,
        procedure_template_rule_number_pairs::organization_id,
        procedure_template_rule_number_pairs::right_name
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_rule_number_pairs::left_name>
        for <procedure_template_rule_number_pairs::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(left_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if left_name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_rule_number_pairs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rule_number_pairs::left_name::NAME,
                    ),
                );
            }
            if left_name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_rule_number_pairs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rule_number_pairs::left_name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_rule_number_pairs::right_name>
        for <procedure_template_rule_number_pairs::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(right_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if right_name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_rule_number_pairs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rule_number_pairs::right_name::NAME,
                    ),
                );
            }
            if right_name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_rule_number_pairs::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rule_number_pairs::right_name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateRuleNumberPair {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateRuleNumberPairKey {
            ProcedureTemplateRuleNumberPairKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_rule_number_pairs`.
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
    pub struct ProcedureTemplateRuleNumberPairKey {
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_rule_number_pairs` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateRuleNumberPairKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateRuleNumberPairKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateRuleNumberPairKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateRuleNumberPairKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_rule_number_pairs::table>
            + ::diesel_builders::SetColumn<
                procedure_template_rule_number_pairs::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                procedure_template_rule_number_pairs::procedure_template_id,
            > + ::diesel_builders::SetColumn<procedure_template_rule_number_pairs::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_rule_number_pairs::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateRuleNumberPairKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_rule_number_pairs::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_rule_number_pairs::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_rule_number_pairs::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_rule_number_pairs::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateRuleNumberPairKey>
        for (
            procedure_template_rule_number_pairs::procedure_template_namespace_id,
            procedure_template_rule_number_pairs::procedure_template_id,
            procedure_template_rule_number_pairs::namespace_id,
            procedure_template_rule_number_pairs::id,
        )
    {
        type Output = <(
            procedure_template_rule_number_pairs::procedure_template_namespace_id,
            procedure_template_rule_number_pairs::procedure_template_id,
            procedure_template_rule_number_pairs::namespace_id,
            procedure_template_rule_number_pairs::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateRuleNumberPairKey) -> Self::Output {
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
        procedure_template_rule_number_pairs,
        ::aps_procedure_templates::procedure_template_rule_reads
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_rule_number_pairs,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_rule_number_pairs_model::*;
pub mod procedure_template_rule_reads_model {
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
    /// A name a rule reads, a variable of the rule's template or a built-in.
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
                procedure_template_namespace_id,
                procedure_template_id,
                rule_namespace_id,
                rule_id,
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
    #[diesel(table_name = procedure_template_rule_reads)]
    pub struct ProcedureTemplateRuleRead {
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the rule, which owns the read.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the read.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template of the rule.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `rule_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_namespace_id: ::rosetta_uuid::Uuid,
        /// Rule reading the name.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_id: ::rosetta_uuid::Uuid,
        /// Name as the text of the rule writes it.
        name: String,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_rule_reads::procedure_template_namespace_id,
        procedure_template_rule_reads::procedure_template_id,
        procedure_template_rule_reads::rule_namespace_id,
        procedure_template_rule_reads::rule_id,
        procedure_template_rule_reads::name,
        procedure_template_rule_reads::organization_namespace_id,
        procedure_template_rule_reads::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_rule_reads::name>
        for <procedure_template_rule_reads::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_rule_reads::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rule_reads::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_rule_reads::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rule_reads::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateRuleRead {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateRuleReadKey {
            ProcedureTemplateRuleReadKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_rule_reads`.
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
    pub struct ProcedureTemplateRuleReadKey {
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_rule_reads` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateRuleReadKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateRuleReadKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateRuleReadKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateRuleReadKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_rule_reads::table>
            + ::diesel_builders::SetColumn<
                procedure_template_rule_reads::procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_rule_reads::procedure_template_id>
            + ::diesel_builders::SetColumn<procedure_template_rule_reads::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_rule_reads::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateRuleReadKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_rule_reads::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_rule_reads::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<procedure_template_rule_reads::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_rule_reads::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateRuleReadKey>
        for (
            procedure_template_rule_reads::procedure_template_namespace_id,
            procedure_template_rule_reads::procedure_template_id,
            procedure_template_rule_reads::namespace_id,
            procedure_template_rule_reads::id,
        )
    {
        type Output = <(
            procedure_template_rule_reads::procedure_template_namespace_id,
            procedure_template_rule_reads::procedure_template_id,
            procedure_template_rule_reads::namespace_id,
            procedure_template_rule_reads::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateRuleReadKey) -> Self::Output {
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
        procedure_template_rule_reads,
        ::aps_procedure_templates::procedure_template_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_rule_reads,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_rule_reads_model::*;
pub mod procedure_template_rules_model {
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
    /// A rule of a template, a boolean expression read in the frame of a run of
    /// that template.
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
    #[diesel(table_name = procedure_template_rules)]
    pub struct ProcedureTemplateRule {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the rule.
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
        /// Template whose frame the rule reads.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Text of the rule.
        expression: String,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_rules::procedure_template_namespace_id,
        procedure_template_rules::procedure_template_id,
        procedure_template_rules::namespace_id,
        procedure_template_rules::id,
        procedure_template_rules::organization_namespace_id,
        procedure_template_rules::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_rules::expression>
        for <procedure_template_rules::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(expression: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if expression.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rules::expression::NAME,
                    ),
                );
            }
            if expression.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_rules::expression::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateRule {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateRuleKey {
            ProcedureTemplateRuleKey {
                procedure_template_namespace_id: self.procedure_template_namespace_id,
                procedure_template_id: self.procedure_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_rules`.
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
    pub struct ProcedureTemplateRuleKey {
        /// The `procedure_template_namespace_id` column of the key.
        pub procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_template_id` column of the key.
        pub procedure_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_rules` row from one key on
    /// its builder.
    pub trait SetProcedureTemplateRuleKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateRuleKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateRuleKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateRuleKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_rules::table>
            + ::diesel_builders::SetColumn<procedure_template_rules::procedure_template_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_rules::procedure_template_id>
            + ::diesel_builders::SetColumn<procedure_template_rules::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_rules::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateRuleKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_rules::procedure_template_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_rules::procedure_template_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<procedure_template_rules::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_rules::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateRuleKey>
        for (
            procedure_template_rules::procedure_template_namespace_id,
            procedure_template_rules::procedure_template_id,
            procedure_template_rules::namespace_id,
            procedure_template_rules::id,
        )
    {
        type Output = <(
            procedure_template_rules::procedure_template_namespace_id,
            procedure_template_rules::procedure_template_id,
            procedure_template_rules::namespace_id,
            procedure_template_rules::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateRuleKey) -> Self::Output {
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
        procedure_template_rules,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_rules_model::*;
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
    #[diesel(belongs_to(aps_table_names::TableName, foreign_key = table_name_id))]
    #[diesel(
        belongs_to(
            aps_procedure_templates::ProcedureTemplateState,
            foreign_key = state_id
        )
    )]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                live_namespace_id,
                live_id,
                project_namespace_id,
                project_id
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::parent_namespace_id,
                ::aps_resources::resources::parent_id
            )
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_table_names::table_names::id)))]
    #[table_model(
        foreign_key(
            (state_id),
            (::aps_procedure_templates::procedure_template_states::id)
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
    #[table_model(
        foreign_key(
            (
                live_namespace_id,
                live_id,
                live_kind,
                organization_namespace_id,
                organization_id
            ),
            (
                procedure_templates::namespace_id,
                procedure_templates::id,
                procedure_templates::kind,
                procedure_templates::organization_namespace_id,
                procedure_templates::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_templates)]
    pub struct ProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the connetto `resource` this template or template copy
        /// extends.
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
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto project holding the live template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Most concrete APS table holding this template.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Name shared by every version of the template, unique per version
        /// among the live templates of the project.
        name: String,
        /// Free-text description of what the procedure achieves.
        #[table_model(database_default)]
        description: Option<String>,
        /// Instruction a person follows to perform the procedure.
        #[table_model(database_default)]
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
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        previous_version_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Published version this draft revises, absent on the first version.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        previous_version_id: Option<::rosetta_uuid::Uuid>,
        /// Version number of `previous_version_id`.
        #[table_model(database_default)]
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
        /// Namespace of `live_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        live_namespace_id: ::rosetta_uuid::Uuid,
        /// Live template this row copies, the row itself for a live template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        live_id: ::rosetta_uuid::Uuid,
        /// Constant `ownable`, the resource kind of `live_id`.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        live_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::resources::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Resource kind, `ownable` for a live template and the copy kind for a
        /// fork, savepoint, proposal or revision.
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
        procedure_templates::kind,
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
            if !((*kind == ::aps_authz_resource_kind::ResourceKind::Ownable)
                || (*kind == ::aps_authz_resource_kind::ResourceKind::Fork)
                || (*kind == ::aps_authz_resource_kind::ResourceKind::Savepoint)
                || (*kind == ::aps_authz_resource_kind::ResourceKind::Proposal)
                || (*kind == ::aps_authz_resource_kind::ResourceKind::Revision))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedure_templates::kind::NAME],
                    "kind = ANY(ARRAY['ownable'::authz.resource_kind, 'fork'::authz.resource_kind, 'savepoint'::authz.resource_kind, 'proposal'::authz.resource_kind, 'revision'::authz.resource_kind])",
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
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_templates::previous_version_id,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_templates::previous_version,
                    >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
            if let (
                Some(namespace_id),
                Some(id),
                Some(previous_version_id),
                Some(first_version_namespace_id),
                Some(first_version_id),
                Some(kind),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::previous_version_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::first_version_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::first_version_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::kind,
                >>::may_get_column_ref(self),
            )
                && !((*previous_version_id).is_some()
                    || (*kind != ::aps_authz_resource_kind::ResourceKind::Ownable)
                    || ((*first_version_namespace_id == *namespace_id)
                        && (*first_version_id == *id)))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_templates::previous_version_id::NAME,
                            crate::procedure_templates::kind::NAME,
                            crate::procedure_templates::first_version_namespace_id::NAME,
                            crate::procedure_templates::namespace_id::NAME,
                            crate::procedure_templates::first_version_id::NAME,
                            crate::procedure_templates::id::NAME,
                        ],
                        "(previous_version_id IS NOT NULL) OR (kind <> 'ownable'::authz.resource_kind) OR ((first_version_namespace_id = namespace_id) AND (first_version_id = id))",
                    ),
                );
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(live_namespace_id),
                Some(live_id),
                Some(kind),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::live_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::live_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::kind,
                >>::may_get_column_ref(self),
            )
                && (*kind == ::aps_authz_resource_kind::ResourceKind::Ownable)
                    != ((*live_namespace_id == *namespace_id) && (*live_id == *id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_templates::kind::NAME,
                            crate::procedure_templates::live_namespace_id::NAME,
                            crate::procedure_templates::namespace_id::NAME,
                            crate::procedure_templates::live_id::NAME,
                            crate::procedure_templates::id::NAME,
                        ],
                        "(kind = 'ownable'::authz.resource_kind) = ((live_namespace_id = namespace_id) AND (live_id = id))",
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
        ::aps_procedure_templates::procedure_template_states
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_templates,
        ::aps_table_names::table_names
    );
}
pub use procedure_templates_model::*;
