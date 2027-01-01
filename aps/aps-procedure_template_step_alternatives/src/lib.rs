#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_template_step_alternatives;
pub mod asset_model_ancestors_model {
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
    /// Reflexive transitive closure maintained when an asset model is inserted.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        descendant_model_namespace_id,
        descendant_model_id,
        ancestor_model_namespace_id,
        ancestor_model_id
    ))]
    #[table_model(
        foreign_key(
            (
                descendant_model_namespace_id,
                descendant_model_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id,
                ::aps_asset_models::asset_models::organization_namespace_id,
                ::aps_asset_models::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                descendant_model_namespace_id,
                descendant_model_id,
                parent_model_namespace_id,
                parent_model_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id,
                ::aps_asset_models::asset_models::parent_model_namespace_id,
                ::aps_asset_models::asset_models::parent_model_id,
                ::aps_asset_models::asset_models::organization_namespace_id,
                ::aps_asset_models::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (ancestor_model_namespace_id, ancestor_model_id),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_model_namespace_id,
                parent_model_id,
                ancestor_model_namespace_id,
                ancestor_model_id
            ),
            (
                asset_model_ancestors::descendant_model_namespace_id,
                asset_model_ancestors::descendant_model_id,
                asset_model_ancestors::ancestor_model_namespace_id,
                asset_model_ancestors::ancestor_model_id
            )
        )
    )]
    #[diesel(table_name = asset_model_ancestors)]
    pub struct AssetModelAncestor {
        /// Namespace of `descendant_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        descendant_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model whose ancestors the row lists.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        descendant_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `ancestor_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ancestor_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Ancestor of the descendant, or the descendant itself.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ancestor_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the descendant.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent of the descendant, through which the ancestor is reached.
        /// Null on the reflexive row.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        asset_model_ancestors::descendant_model_namespace_id,
        asset_model_ancestors::descendant_model_id,
        asset_model_ancestors::ancestor_model_namespace_id,
        asset_model_ancestors::ancestor_model_id,
        asset_model_ancestors::organization_namespace_id,
        asset_model_ancestors::organization_id
    );
    impl ::diesel_builders::ValidateRecord<asset_model_ancestors::table>
        for <asset_model_ancestors::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(parent_model_namespace_id), Some(parent_model_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::parent_model_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::parent_model_id,
                    >>::may_get_column_ref(self),
                )
                && (*parent_model_namespace_id).is_none() != (*parent_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_model_ancestors::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_model_ancestors::parent_model_namespace_id::NAME,
                            crate::asset_model_ancestors::parent_model_id::NAME,
                        ],
                        "(parent_model_namespace_id IS NULL) = (parent_model_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(descendant_model_namespace_id),
                Some(descendant_model_id),
                Some(ancestor_model_namespace_id),
                Some(ancestor_model_id),
                Some(parent_model_id),
            ) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::descendant_model_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::descendant_model_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::ancestor_model_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::ancestor_model_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::parent_model_id,
                    >>::may_get_column_ref(self),
                )
                && (*parent_model_id).is_none()
                    != ((*descendant_model_namespace_id == *ancestor_model_namespace_id)
                        && (*descendant_model_id == *ancestor_model_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_model_ancestors::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_model_ancestors::parent_model_id::NAME,
                            crate::asset_model_ancestors::descendant_model_namespace_id::NAME,
                            crate::asset_model_ancestors::ancestor_model_namespace_id::NAME,
                            crate::asset_model_ancestors::descendant_model_id::NAME,
                            crate::asset_model_ancestors::ancestor_model_id::NAME,
                        ],
                        "(parent_model_id IS NULL) = ((descendant_model_namespace_id = ancestor_model_namespace_id) AND (descendant_model_id = ancestor_model_id))",
                    ),
                );
            }
            Ok(())
        }
    }
    impl AssetModelAncestor {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetModelAncestorKey {
            AssetModelAncestorKey {
                descendant_model_namespace_id: self.descendant_model_namespace_id,
                descendant_model_id: self.descendant_model_id,
                ancestor_model_namespace_id: self.ancestor_model_namespace_id,
                ancestor_model_id: self.ancestor_model_id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `asset_model_ancestors (ancestor_model_namespace_id,
        /// ancestor_model_id) REFERENCES asset_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn ancestor_model_key(&self) -> ::aps_asset_models::AssetModelKey {
            ::aps_asset_models::AssetModelKey {
                namespace_id: self.ancestor_model_namespace_id,
                id: self.ancestor_model_id,
            }
        }
        /// Returns the key of the `asset_model_ancestors` row that foreign key
        /// `asset_model_ancestors (parent_model_namespace_id, parent_model_id,
        /// ancestor_model_namespace_id, ancestor_model_id) REFERENCES
        /// asset_model_ancestors (descendant_model_namespace_id,
        /// descendant_model_id, ancestor_model_namespace_id,
        /// ancestor_model_id)` references, or `None` while one of its columns
        /// is null.
        #[inline]
        #[must_use]
        pub fn asset_model_ancestor_key(&self) -> Option<AssetModelAncestorKey> {
            Some(AssetModelAncestorKey {
                descendant_model_namespace_id: self.parent_model_namespace_id?,
                descendant_model_id: self.parent_model_id?,
                ancestor_model_namespace_id: self.ancestor_model_namespace_id,
                ancestor_model_id: self.ancestor_model_id,
            })
        }
    }
    /// The primary key of a row of `asset_model_ancestors`.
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
    pub struct AssetModelAncestorKey {
        /// The `descendant_model_namespace_id` column of the key.
        pub descendant_model_namespace_id: ::rosetta_uuid::Uuid,
        /// The `descendant_model_id` column of the key.
        pub descendant_model_id: ::rosetta_uuid::Uuid,
        /// The `ancestor_model_namespace_id` column of the key.
        pub ancestor_model_namespace_id: ::rosetta_uuid::Uuid,
        /// The `ancestor_model_id` column of the key.
        pub ancestor_model_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_model_ancestors` row from one key on
    /// its builder.
    pub trait SetAssetModelAncestorKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetModelAncestorKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetModelAncestorKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelAncestorKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_model_ancestors::table>
            + ::diesel_builders::SetColumn<asset_model_ancestors::descendant_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::descendant_model_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetModelAncestorKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::descendant_model_namespace_id,
            >::set_column(self, key.descendant_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::descendant_model_id>::set_column(
                self,
                key.descendant_model_id,
            );
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::set_column(self, key.ancestor_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::ancestor_model_id>::set_column(
                self,
                key.ancestor_model_id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetModelAncestorKey>
        for (
            asset_model_ancestors::descendant_model_namespace_id,
            asset_model_ancestors::descendant_model_id,
            asset_model_ancestors::ancestor_model_namespace_id,
            asset_model_ancestors::ancestor_model_id,
        )
    {
        type Output = <(
            asset_model_ancestors::descendant_model_namespace_id,
            asset_model_ancestors::descendant_model_id,
            asset_model_ancestors::ancestor_model_namespace_id,
            asset_model_ancestors::ancestor_model_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AssetModelAncestorKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.descendant_model_namespace_id,
                    key.descendant_model_id,
                    key.ancestor_model_namespace_id,
                    key.ancestor_model_id,
                ),
            )
        }
    }
    /// Sets the `ancestor_model_namespace_id, ancestor_model_id` columns of a
    /// `asset_model_ancestors` row from one key on its builder.
    pub trait SetAssetModelAncestorAncestorModelKey: Sized {
        /// Sets `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        fn ancestor_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
        /// Sets `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        #[inline]
        #[must_use]
        fn ancestor_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
            self.ancestor_model_key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelAncestorAncestorModelKey for T
    where
        T: ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_id>,
    {
        #[inline]
        fn ancestor_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::ancestor_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `parent_model_namespace_id, parent_model_id,
    /// ancestor_model_namespace_id, ancestor_model_id` columns of a
    /// `asset_model_ancestors` row from one key on its builder.
    pub trait SetAssetModelAncestorAssetModelAncestorKey: Sized {
        /// Sets `parent_model_namespace_id`, `parent_model_id`,
        /// `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        fn asset_model_ancestor_key_ref(&mut self, key: AssetModelAncestorKey) -> &mut Self;
        /// Sets `parent_model_namespace_id`, `parent_model_id`,
        /// `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_model_ancestor_key(mut self, key: AssetModelAncestorKey) -> Self {
            self.asset_model_ancestor_key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelAncestorAssetModelAncestorKey for T
    where
        T: ::diesel_builders::SetColumn<asset_model_ancestors::parent_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::parent_model_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_ancestors::ancestor_model_id>,
    {
        #[inline]
        fn asset_model_ancestor_key_ref(&mut self, key: AssetModelAncestorKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::parent_model_namespace_id,
            >::set_column(self, key.descendant_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::parent_model_id>::set_column(
                self,
                key.descendant_model_id,
            );
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::set_column(self, key.ancestor_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::ancestor_model_id>::set_column(
                self,
                key.ancestor_model_id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_model_ancestors, aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_model_ancestors,
        ::aps_asset_models::asset_models
    );
}
pub use asset_model_ancestors_model::*;
pub mod procedure_template_argument_values_model {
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
    /// A fixed value a step passes to an input of one of its alternatives.
    #[table_model(ancestors(aps_values::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(parent_template_namespace_id, parent_template_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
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
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                child_template_namespace_id,
                child_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_variable_namespace_id,
                child_variable_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id
            )
        )
    )]
    #[table_model(default(
        aps_values::values::table_name_id,
        ::aps_public_table_kind::TableKind::ProcedureTemplateArgumentValues
    ))]
    #[diesel(table_name = procedure_template_argument_values)]
    pub struct ProcedureTemplateArgumentValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `procedure_template_argument_values`, the table of this
        /// row.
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
        /// connetto organization owning the template of the step.
        #[same_as(aps_values::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the step, which owns the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step passing the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_id`.
        #[same_as(aps_values::values::declaration_owner_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative of the step receiving the value.
        #[same_as(aps_values::values::declaration_owner_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_variable_id`.
        #[same_as(aps_values::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Input of the alternative receiving the value.
        #[same_as(aps_values::values::declaration_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_argument_values::step_namespace_id,
        procedure_template_argument_values::step_id,
        procedure_template_argument_values::child_template_namespace_id,
        procedure_template_argument_values::child_template_id,
        procedure_template_argument_values::child_variable_namespace_id,
        procedure_template_argument_values::child_variable_id,
        procedure_template_argument_values::parent_template_namespace_id,
        procedure_template_argument_values::parent_template_id,
        procedure_template_argument_values::organization_namespace_id,
        procedure_template_argument_values::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_values::values::resource_namespace_id>
        for ProcedureTemplateArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_argument_values::parent_template_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.parent_template_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::resource_id>
        for ProcedureTemplateArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_argument_values::parent_template_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.parent_template_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::namespace_id>
        for ProcedureTemplateArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_argument_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::id> for ProcedureTemplateArgumentValue {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_argument_values::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ProcedureTemplateArgumentValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateArgumentValueKey {
            ProcedureTemplateArgumentValueKey {
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `procedure_template_argument_values (child_template_namespace_id,
        /// child_template_id, child_variable_namespace_id, child_variable_id)
        /// REFERENCES value_declarations (owner_namespace_id, owner_id,
        /// namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn child_variable_key(&self) -> ::aps_quantity_kinds::ValueDeclarationKey {
            ::aps_quantity_kinds::ValueDeclarationKey {
                owner_namespace_id: self.child_template_namespace_id,
                owner_id: self.child_template_id,
                namespace_id: self.child_variable_namespace_id,
                id: self.child_variable_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_argument_values`.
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
    pub struct ProcedureTemplateArgumentValueKey {
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_argument_values` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateArgumentValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateArgumentValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateArgumentValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateArgumentValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_argument_values::table>
            + ::diesel_builders::SetColumn<
                procedure_template_argument_values::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_argument_values::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_argument_values::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_argument_values::id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_id>
            + ::diesel_builders::SetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateArgumentValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_argument_values::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::resource_namespace_id>::set_column(
                self,
                key.parent_template_namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::resource_id>::set_column(
                self,
                key.parent_template_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::id>::set_column(self, key.id);
            self
        }
    }
    impl From<ProcedureTemplateArgumentValueKey> for ::aps_values::ValueKey {
        #[inline]
        fn from(key: ProcedureTemplateArgumentValueKey) -> Self {
            Self {
                resource_namespace_id: key.parent_template_namespace_id,
                resource_id: key.parent_template_id,
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateArgumentValueKey>
        for (
            procedure_template_argument_values::parent_template_namespace_id,
            procedure_template_argument_values::parent_template_id,
            procedure_template_argument_values::namespace_id,
            procedure_template_argument_values::id,
        )
    {
        type Output = <(
            procedure_template_argument_values::parent_template_namespace_id,
            procedure_template_argument_values::parent_template_id,
            procedure_template_argument_values::namespace_id,
            procedure_template_argument_values::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateArgumentValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.namespace_id,
                    key.id,
                ),
            )
        }
    }
    /// Sets the `child_template_namespace_id, child_template_id,
    /// child_variable_namespace_id, child_variable_id` columns of a
    /// `procedure_template_argument_values` row from one key on its builder.
    pub trait SetProcedureTemplateArgumentValueChildVariableKey: Sized {
        /// Sets `child_template_namespace_id`, `child_template_id`,
        /// `child_variable_namespace_id`, `child_variable_id` from `key`.
        fn child_variable_key_ref(
            &mut self,
            key: ::aps_quantity_kinds::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `child_template_namespace_id`, `child_template_id`,
        /// `child_variable_namespace_id`, `child_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn child_variable_key(mut self, key: ::aps_quantity_kinds::ValueDeclarationKey) -> Self {
            self.child_variable_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateArgumentValueChildVariableKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_argument_values::child_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_argument_values::child_template_id>
            + ::diesel_builders::SetColumn<
                procedure_template_argument_values::child_variable_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_argument_values::child_variable_id>,
    {
        #[inline]
        fn child_variable_key_ref(
            &mut self,
            key: ::aps_quantity_kinds::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::child_template_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::child_template_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::child_variable_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::child_variable_id,
            >::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_quantity_kinds::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_values::values
    );
}
pub use procedure_template_argument_values_model::*;
pub mod procedure_template_call_bindings_model {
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
    /// Binds a variable of a template a step calls to a variable of the
    /// template the step belongs to.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(parent_template_namespace_id, parent_template_id, namespace_id, id))]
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
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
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
                parent_template_namespace_id,
                parent_template_id,
                parent_variable_namespace_id,
                parent_variable_id,
                organization_namespace_id,
                organization_id,
                parent_value_kind_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                parent_variable_namespace_id,
                parent_variable_id,
                organization_namespace_id,
                organization_id,
                batch_asset_model_namespace_id,
                batch_asset_model_id,
                batch_asset_model_organization_namespace_id,
                batch_asset_model_organization_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::asset_model_namespace_id,
                ::aps_quantity_kinds::value_declarations::asset_model_id,
                ::aps_quantity_kinds::value_declarations::asset_model_organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::asset_model_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_variable_namespace_id,
                child_variable_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_value_kind_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_variable_namespace_id,
                child_variable_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_has_asset_model,
                child_has_role
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::has_asset_model,
                ::aps_quantity_kinds::value_declarations::has_role
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_variable_namespace_id,
                child_variable_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_asset_model_namespace_id,
                child_asset_model_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::asset_model_namespace_id,
                ::aps_quantity_kinds::value_declarations::asset_model_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_variable_namespace_id,
                child_variable_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_role_id
            ),
            (
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
                ::aps_quantity_kinds::value_declarations::owner_id,
                ::aps_quantity_kinds::value_declarations::namespace_id,
                ::aps_quantity_kinds::value_declarations::id,
                ::aps_quantity_kinds::value_declarations::organization_namespace_id,
                ::aps_quantity_kinds::value_declarations::organization_id,
                ::aps_quantity_kinds::value_declarations::role_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_variable_namespace_id,
                child_variable_id,
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_direction_id
            ),
            (
                ::aps_procedure_template_step_alternatives::procedure_template_variables::namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_variables::id,
                ::aps_procedure_template_step_alternatives::procedure_template_variables::procedure_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_variables::procedure_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_variables::organization_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_variables::organization_id,
                ::aps_procedure_template_step_alternatives::procedure_template_variables::direction_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                batch_asset_model_namespace_id,
                batch_asset_model_id,
                element_asset_model_namespace_id,
                element_asset_model_id,
                batch_asset_model_organization_namespace_id,
                batch_asset_model_organization_id
            ),
            (
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::descendant_model_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::ancestor_model_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::organization_namespace_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_call_bindings)]
    pub struct ProcedureTemplateCallBinding {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the binding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step calling the template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step calls, one of its alternatives.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the called template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_id: ::rosetta_uuid::Uuid,
        /// Kind of the callee declaration.
        #[infallible]
        child_value_kind_id: String,
        /// Kind of the caller declaration.
        #[infallible]
        parent_value_kind_id: String,
        /// Whether this binding passes one collection element.
        #[table_model(generated)]
        binds_element: bool,
        /// Namespace of `batch_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Model of the collection an element binding iterates.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `batch_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_asset_model_organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto organization owning `batch_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_asset_model_organization_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `element_asset_model_id`.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        element_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Callee model required by an element binding.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        element_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Whether the callee variable names an asset model.
        #[infallible]
        child_has_asset_model: bool,
        /// Whether the callee variable names a role.
        #[infallible]
        child_has_role: bool,
        /// Namespace of `child_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Asset model copied from the callee declaration.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Role copied from the callee declaration.
        #[infallible]
        child_role_id: Option<String>,
        /// Direction of `child_variable_id`, copied from it.
        #[infallible]
        child_direction_id: String,
        /// Name of `child_variable_id` when it is an output that may end
        /// without a value, copied from the callee.
        child_empty_output_name: Option<String>,
        /// Namespace of `parent_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_variable_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_call_bindings::step_namespace_id,
        procedure_template_call_bindings::step_id,
        procedure_template_call_bindings::child_variable_namespace_id,
        procedure_template_call_bindings::child_variable_id,
        procedure_template_call_bindings::parent_template_namespace_id,
        procedure_template_call_bindings::parent_template_id,
        procedure_template_call_bindings::organization_namespace_id,
        procedure_template_call_bindings::organization_id
    );
    impl
        ::diesel_builders::ValidateColumn<procedure_template_call_bindings::child_empty_output_name>
        for <procedure_template_call_bindings::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(child_empty_output_name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if child_empty_output_name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_call_bindings::child_empty_output_name::NAME,
                    ),
                );
            }
            if child_empty_output_name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_call_bindings::child_empty_output_name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_call_bindings::table>
        for <procedure_template_call_bindings::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(child_has_asset_model),
                Some(child_asset_model_namespace_id),
                Some(child_asset_model_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_has_asset_model,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_asset_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_asset_model_id,
                >>::may_get_column_ref(self),
            ) {
                if *child_has_asset_model != (*child_asset_model_namespace_id).is_some() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_call_bindings::child_has_asset_model::NAME,
                                crate::procedure_template_call_bindings::child_asset_model_namespace_id::NAME,
                            ],
                            "child_has_asset_model = (child_asset_model_namespace_id IS NOT NULL)",
                        ),
                    );
                }
                if *child_has_asset_model != (*child_asset_model_id).is_some() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_call_bindings::child_has_asset_model::NAME,
                                crate::procedure_template_call_bindings::child_asset_model_id::NAME,
                            ],
                            "child_has_asset_model = (child_asset_model_id IS NOT NULL)",
                        ),
                    );
                }
            }
            if let (Some(child_has_role), Some(child_role_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_has_role,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_call_bindings::child_role_id,
                >>::may_get_column_ref(self),
            ) && *child_has_role != child_role_id.as_deref().is_some()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_call_bindings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_call_bindings::child_has_role::NAME,
                            crate::procedure_template_call_bindings::child_role_id::NAME,
                        ],
                        "child_has_role = (child_role_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateCallBinding {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateCallBindingKey {
            ProcedureTemplateCallBindingKey {
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_call_bindings`.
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
    pub struct ProcedureTemplateCallBindingKey {
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_call_bindings` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateCallBindingKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateCallBindingKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateCallBindingKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateCallBindingKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_call_bindings::table>
            + ::diesel_builders::SetColumn<
                procedure_template_call_bindings::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_call_bindings::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_call_bindings::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_call_bindings::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateCallBindingKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_call_bindings::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_call_bindings::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_call_bindings::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_call_bindings::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateCallBindingKey>
        for (
            procedure_template_call_bindings::parent_template_namespace_id,
            procedure_template_call_bindings::parent_template_id,
            procedure_template_call_bindings::namespace_id,
            procedure_template_call_bindings::id,
        )
    {
        type Output = <(
            procedure_template_call_bindings::parent_template_namespace_id,
            procedure_template_call_bindings::parent_template_id,
            procedure_template_call_bindings::namespace_id,
            procedure_template_call_bindings::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateCallBindingKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.namespace_id,
                    key.id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_procedure_template_step_alternatives::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_procedure_template_step_alternatives::procedure_template_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_quantity_kinds::value_declarations
    );
}
pub use procedure_template_call_bindings_model::*;
pub mod procedure_template_slot_bindings_model {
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
    /// Binds a slot of a step alternative's child template to a slot of the
    /// parent template, so the child procedure must use the asset the parent
    /// procedure binds there. Two steps bound to one parent slot share that
    /// asset. The parent slot may narrow the child slot's model, and the pair
    /// of roles must be admitted by `slot_role_pairs`. Publication admits one
    /// step producing a parent slot and one consuming it, through one child
    /// slot of each alternative.
    #[diesel(primary_key(
        parent_template_namespace_id,
        parent_template_id,
        step_namespace_id,
        step_id,
        child_slot_namespace_id,
        child_slot_id
    ))]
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
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_slot_namespace_id,
                child_slot_id,
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_minimum_count,
                child_maximum_bounded
            ),
            (
                ::aps_slot_roles::procedure_template_slots::namespace_id,
                ::aps_slot_roles::procedure_template_slots::id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_namespace_id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_id,
                ::aps_slot_roles::procedure_template_slots::organization_namespace_id,
                ::aps_slot_roles::procedure_template_slots::organization_id,
                ::aps_slot_roles::procedure_template_slots::minimum_count,
                ::aps_slot_roles::procedure_template_slots::maximum_bounded
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_slot_namespace_id,
                child_slot_id,
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_maximum_count
            ),
            (
                ::aps_slot_roles::procedure_template_slots::namespace_id,
                ::aps_slot_roles::procedure_template_slots::id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_namespace_id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_id,
                ::aps_slot_roles::procedure_template_slots::organization_namespace_id,
                ::aps_slot_roles::procedure_template_slots::organization_id,
                ::aps_slot_roles::procedure_template_slots::maximum_count
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_slot_namespace_id,
                child_slot_id,
                child_template_namespace_id,
                child_template_id,
                child_asset_model_namespace_id,
                child_asset_model_id,
                child_role_id,
                child_template_organization_namespace_id,
                child_template_organization_id
            ),
            (
                ::aps_slot_roles::procedure_template_slots::namespace_id,
                ::aps_slot_roles::procedure_template_slots::id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_namespace_id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_namespace_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_id,
                ::aps_slot_roles::procedure_template_slots::role_id,
                ::aps_slot_roles::procedure_template_slots::organization_namespace_id,
                ::aps_slot_roles::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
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
                parent_template_namespace_id,
                parent_template_id,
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
            (
                parent_slot_namespace_id,
                parent_slot_id,
                parent_template_namespace_id,
                parent_template_id,
                parent_asset_model_namespace_id,
                parent_asset_model_id,
                parent_role_id,
                organization_namespace_id,
                organization_id,
                parent_asset_model_organization_namespace_id,
                parent_asset_model_organization_id
            ),
            (
                ::aps_slot_roles::procedure_template_slots::namespace_id,
                ::aps_slot_roles::procedure_template_slots::id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_namespace_id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_namespace_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_id,
                ::aps_slot_roles::procedure_template_slots::role_id,
                ::aps_slot_roles::procedure_template_slots::organization_namespace_id,
                ::aps_slot_roles::procedure_template_slots::organization_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_organization_namespace_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_asset_model_namespace_id,
                parent_asset_model_id,
                child_asset_model_namespace_id,
                child_asset_model_id,
                parent_asset_model_organization_namespace_id,
                parent_asset_model_organization_id
            ),
            (
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::descendant_model_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::ancestor_model_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::organization_namespace_id,
                ::aps_procedure_template_step_alternatives::asset_model_ancestors::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (child_role_id, parent_role_id),
            (
                ::aps_procedure_template_step_alternatives::slot_role_pairs::child_role_id,
                ::aps_procedure_template_step_alternatives::slot_role_pairs::parent_role_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_slot_bindings)]
    pub struct ProcedureTemplateSlotBinding {
        /// Namespace of `step_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step whose child slot is bound.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_slot_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot of the step's child template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `child_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative of the step whose slot is bound.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `child_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_slot_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot of the parent template that fills the child slot.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_asset_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the child slot.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_asset_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the parent slot, equal to or below the child slot's.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_asset_model_organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `parent_asset_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Role of the child slot.
        child_role_id: String,
        /// Role of the parent slot.
        parent_role_id: String,
        /// Fewest assets the child slot binds, copied from it.
        child_minimum_count: i32,
        /// Most assets the child slot binds, copied from it. NULL leaves the
        /// number unbounded.
        child_maximum_count: Option<i32>,
        /// Whether `child_maximum_count` bounds the number of assets.
        #[table_model(generated)]
        child_maximum_bounded: bool,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        archived: bool,
    }
    impl ProcedureTemplateSlotBinding {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateSlotBindingKey {
            ProcedureTemplateSlotBindingKey {
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                child_slot_namespace_id: self.child_slot_namespace_id,
                child_slot_id: self.child_slot_id,
            }
        }
        /// Returns the key of the `slot_role_pairs` row that foreign key
        /// `procedure_template_slot_bindings (child_role_id, parent_role_id)
        /// REFERENCES slot_role_pairs (child_role_id, parent_role_id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn slot_role_pair_key(
            &self,
        ) -> ::aps_procedure_template_step_alternatives::SlotRolePairKey {
            ::aps_procedure_template_step_alternatives::SlotRolePairKey {
                child_role_id: self.child_role_id.clone(),
                parent_role_id: self.parent_role_id.clone(),
            }
        }
    }
    /// The primary key of a row of `procedure_template_slot_bindings`.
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
    pub struct ProcedureTemplateSlotBindingKey {
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `child_slot_namespace_id` column of the key.
        pub child_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// The `child_slot_id` column of the key.
        pub child_slot_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_slot_bindings` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateSlotBindingKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateSlotBindingKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateSlotBindingKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateSlotBindingKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_slot_bindings::table>
            + ::diesel_builders::SetColumn<
                procedure_template_slot_bindings::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_slot_bindings::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::step_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_slot_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_slot_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateSlotBindingKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_slot_bindings::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_slot_namespace_id,
            >::set_column(self, key.child_slot_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_slot_id,
            >::set_column(self, key.child_slot_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateSlotBindingKey>
        for (
            procedure_template_slot_bindings::parent_template_namespace_id,
            procedure_template_slot_bindings::parent_template_id,
            procedure_template_slot_bindings::step_namespace_id,
            procedure_template_slot_bindings::step_id,
            procedure_template_slot_bindings::child_slot_namespace_id,
            procedure_template_slot_bindings::child_slot_id,
        )
    {
        type Output = <(
            procedure_template_slot_bindings::parent_template_namespace_id,
            procedure_template_slot_bindings::parent_template_id,
            procedure_template_slot_bindings::step_namespace_id,
            procedure_template_slot_bindings::step_id,
            procedure_template_slot_bindings::child_slot_namespace_id,
            procedure_template_slot_bindings::child_slot_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateSlotBindingKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.step_namespace_id,
                    key.step_id,
                    key.child_slot_namespace_id,
                    key.child_slot_id,
                ),
            )
        }
    }
    /// Sets the `child_role_id, parent_role_id` columns of a
    /// `procedure_template_slot_bindings` row from one key on its builder.
    pub trait SetProcedureTemplateSlotBindingSlotRolePairKey: Sized {
        /// Sets `child_role_id`, `parent_role_id` from `key`.
        fn slot_role_pair_key_ref(
            &mut self,
            key: ::aps_procedure_template_step_alternatives::SlotRolePairKey,
        ) -> &mut Self;
        /// Sets `child_role_id`, `parent_role_id` from `key`.
        #[inline]
        #[must_use]
        fn slot_role_pair_key(
            mut self,
            key: ::aps_procedure_template_step_alternatives::SlotRolePairKey,
        ) -> Self {
            self.slot_role_pair_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateSlotBindingSlotRolePairKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_role_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::parent_role_id>,
    {
        #[inline]
        fn slot_role_pair_key_ref(
            &mut self,
            key: ::aps_procedure_template_step_alternatives::SlotRolePairKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_role_id,
            >::set_column(self, key.child_role_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_role_id,
            >::set_column(self, key.parent_role_id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_template_step_alternatives::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_slot_roles::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_template_step_alternatives::slot_role_pairs
    );
}
pub use procedure_template_slot_bindings_model::*;
pub mod procedure_template_step_alternatives_model {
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
    /// A child template a step may run. A run of the step runs one alternative,
    /// the first in `position` order whose rule holds, or the one its performer
    /// chooses. The last alternative carries no rule.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        parent_template_namespace_id,
        parent_template_id,
        step_namespace_id,
        step_id,
        child_template_namespace_id,
        child_template_id
    ))]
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
                ::aps_procedure_template_steps::procedure_template_steps::namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::parent_template_id,
                ::aps_procedure_template_steps::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_template_steps::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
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
                parent_template_namespace_id,
                parent_template_id,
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
            (
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id,
                child_template_is_published
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id,
                ::aps_procedure_templates::procedure_templates::is_published
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_template_archived,
                child_template_organization_namespace_id,
                child_template_organization_id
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
            (
                parent_template_namespace_id,
                parent_template_id,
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
    #[diesel(table_name = procedure_template_step_alternatives)]
    pub struct ProcedureTemplateStepAlternative {
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step offering the alternative.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the alternative runs.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_id: ::rosetta_uuid::Uuid,
        /// Requires a callee that has been published.
        #[table_model(generated)]
        child_template_is_published: bool,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Order in which the alternatives' rules are tried.
        position: i32,
        /// Namespace of `rule_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Rule choosing this alternative when it holds.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_id: Option<::rosetta_uuid::Uuid>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `child_template_id`.
        #[table_model(database_default)]
        #[infallible]
        child_template_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_step_alternatives::step_namespace_id,
        procedure_template_step_alternatives::step_id,
        procedure_template_step_alternatives::parent_template_namespace_id,
        procedure_template_step_alternatives::parent_template_id,
        procedure_template_step_alternatives::child_template_namespace_id,
        procedure_template_step_alternatives::child_template_id,
        procedure_template_step_alternatives::organization_namespace_id,
        procedure_template_step_alternatives::organization_id,
        procedure_template_step_alternatives::child_template_organization_namespace_id,
        procedure_template_step_alternatives::child_template_organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_step_alternatives::step_namespace_id,
        procedure_template_step_alternatives::step_id,
        procedure_template_step_alternatives::parent_template_namespace_id,
        procedure_template_step_alternatives::parent_template_id,
        procedure_template_step_alternatives::position,
        procedure_template_step_alternatives::organization_namespace_id,
        procedure_template_step_alternatives::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_step_alternatives::step_namespace_id,
        procedure_template_step_alternatives::step_id,
        procedure_template_step_alternatives::parent_template_namespace_id,
        procedure_template_step_alternatives::parent_template_id,
        procedure_template_step_alternatives::child_template_namespace_id,
        procedure_template_step_alternatives::child_template_id,
        procedure_template_step_alternatives::organization_namespace_id,
        procedure_template_step_alternatives::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_step_alternatives::position>
        for <procedure_template_step_alternatives::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(position: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if position < &0i32 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::procedure_template_step_alternatives::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_step_alternatives::position::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_step_alternatives::table>
        for <procedure_template_step_alternatives::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(rule_namespace_id), Some(rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_alternatives::rule_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_alternatives::rule_id,
                >>::may_get_column_ref(self),
            ) && (*rule_namespace_id).is_none() != (*rule_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_alternatives::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_step_alternatives::rule_namespace_id::NAME,
                            crate::procedure_template_step_alternatives::rule_id::NAME,
                        ],
                        "(rule_namespace_id IS NULL) = (rule_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(parent_template_namespace_id),
                Some(parent_template_id),
                Some(child_template_namespace_id),
                Some(child_template_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_alternatives::parent_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_alternatives::parent_template_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_alternatives::child_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_alternatives::child_template_id,
                >>::may_get_column_ref(self),
            ) && !((*parent_template_namespace_id != *child_template_namespace_id)
                || (*parent_template_id != *child_template_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_alternatives::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_step_alternatives::parent_template_namespace_id::NAME,
                            crate::procedure_template_step_alternatives::child_template_namespace_id::NAME,
                            crate::procedure_template_step_alternatives::parent_template_id::NAME,
                            crate::procedure_template_step_alternatives::child_template_id::NAME,
                        ],
                        "(parent_template_namespace_id <> child_template_namespace_id) OR (parent_template_id <> child_template_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStepAlternative {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepAlternativeKey {
            ProcedureTemplateStepAlternativeKey {
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                child_template_namespace_id: self.child_template_namespace_id,
                child_template_id: self.child_template_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_step_alternatives`.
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
    pub struct ProcedureTemplateStepAlternativeKey {
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `child_template_namespace_id` column of the key.
        pub child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `child_template_id` column of the key.
        pub child_template_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_step_alternatives` row
    /// from one key on its builder.
    pub trait SetProcedureTemplateStepAlternativeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepAlternativeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepAlternativeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepAlternativeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_alternatives::table>
            + ::diesel_builders::SetColumn<
                procedure_template_step_alternatives::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_alternatives::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_step_alternatives::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_alternatives::step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_alternatives::child_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_alternatives::child_template_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepAlternativeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::step_id,
            >::set_column(self, key.step_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::child_template_namespace_id,
            >::set_column(self, key.child_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::child_template_id,
            >::set_column(self, key.child_template_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepAlternativeKey>
        for (
            procedure_template_step_alternatives::parent_template_namespace_id,
            procedure_template_step_alternatives::parent_template_id,
            procedure_template_step_alternatives::step_namespace_id,
            procedure_template_step_alternatives::step_id,
            procedure_template_step_alternatives::child_template_namespace_id,
            procedure_template_step_alternatives::child_template_id,
        )
    {
        type Output = <(
            procedure_template_step_alternatives::parent_template_namespace_id,
            procedure_template_step_alternatives::parent_template_id,
            procedure_template_step_alternatives::step_namespace_id,
            procedure_template_step_alternatives::step_id,
            procedure_template_step_alternatives::child_template_namespace_id,
            procedure_template_step_alternatives::child_template_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepAlternativeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.step_namespace_id,
                    key.step_id,
                    key.child_template_namespace_id,
                    key.child_template_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_alternatives,
        ::aps_procedure_templates::procedure_template_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_alternatives,
        ::aps_procedure_template_steps::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_alternatives,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_step_alternatives_model::*;
pub mod procedure_template_step_parameters_model {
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
        ::diesel_builders::prelude::TableModel,
    )]
    /// The value a parent template fixes for a parameter of a step
    /// alternative's child template, replacing the child's default in that
    /// step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        parent_template_namespace_id,
        parent_template_id,
        step_namespace_id,
        step_id,
        parameter_namespace_id,
        parameter_id
    ))]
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
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::step_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::organization_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives::child_template_organization_id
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
                ::aps_quantity_kinds::procedure_template_parameters::namespace_id,
                ::aps_quantity_kinds::procedure_template_parameters::id,
                ::aps_quantity_kinds::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_quantity_kinds::procedure_template_parameters::procedure_template_id,
                ::aps_quantity_kinds::procedure_template_parameters::value_kind_id,
                ::aps_quantity_kinds::procedure_template_parameters::organization_namespace_id,
                ::aps_quantity_kinds::procedure_template_parameters::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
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
                parent_template_namespace_id,
                parent_template_id,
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
    #[diesel(table_name = procedure_template_step_parameters)]
    pub struct ProcedureTemplateStepParameter {
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step whose child parameter is fixed.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parameter_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_namespace_id: ::rosetta_uuid::Uuid,
        /// Parameter of the step's child template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative of the step declaring the parameter.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_organization_id: ::rosetta_uuid::Uuid,
        /// Kind of the parameter's value.
        #[infallible]
        value_kind_id: String,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Value of a number parameter.
        number_value: Option<f64>,
        /// Value of a text parameter.
        text_value: Option<String>,
        /// Value of a boolean parameter.
        #[infallible]
        boolean_value: Option<bool>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_step_parameters::number_value>
        for <procedure_template_step_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*number_value)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_step_parameters::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*number_value)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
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
    impl ::diesel_builders::ValidateColumn<procedure_template_step_parameters::text_value>
        for <procedure_template_step_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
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
        for <procedure_template_step_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(value_kind_id), Some(number_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::number_value,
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
                        "(number_value IS NOT NULL) = (value_kind_id = 'number'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(text_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::text_value,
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
                        "(text_value IS NOT NULL) = (value_kind_id = 'text'::TEXT)",
                    ),
                );
            }
            if let (Some(value_kind_id), Some(boolean_value)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::value_kind_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_parameters::boolean_value,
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
                        "(boolean_value IS NOT NULL) = (value_kind_id = 'boolean'::TEXT)",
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
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                parameter_namespace_id: self.parameter_namespace_id,
                parameter_id: self.parameter_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_step_parameters`.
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
    pub struct ProcedureTemplateStepParameterKey {
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `parameter_namespace_id` column of the key.
        pub parameter_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parameter_id` column of the key.
        pub parameter_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_step_parameters` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateStepParameterKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepParameterKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepParameterKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepParameterKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_parameters::table>
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_parameters::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::step_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::parameter_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::parameter_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepParameterKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_step_parameters::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::parameter_namespace_id,
            >::set_column(self, key.parameter_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::parameter_id,
            >::set_column(self, key.parameter_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepParameterKey>
        for (
            procedure_template_step_parameters::parent_template_namespace_id,
            procedure_template_step_parameters::parent_template_id,
            procedure_template_step_parameters::step_namespace_id,
            procedure_template_step_parameters::step_id,
            procedure_template_step_parameters::parameter_namespace_id,
            procedure_template_step_parameters::parameter_id,
        )
    {
        type Output = <(
            procedure_template_step_parameters::parent_template_namespace_id,
            procedure_template_step_parameters::parent_template_id,
            procedure_template_step_parameters::step_namespace_id,
            procedure_template_step_parameters::step_id,
            procedure_template_step_parameters::parameter_namespace_id,
            procedure_template_step_parameters::parameter_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepParameterKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.step_namespace_id,
                    key.step_id,
                    key.parameter_namespace_id,
                    key.parameter_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_quantity_kinds::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_procedure_template_step_alternatives::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_step_parameters_model::*;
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
    #[table_model(ancestors(aps_quantity_kinds::value_declarations))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(
            aps_procedure_template_step_alternatives::VariableDirection,
            foreign_key = direction_id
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
                previous_of_variable_namespace_id,
                previous_of_variable_id,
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
            (direction_id),
            (::aps_procedure_template_step_alternatives::variable_directions::id)
        )
    )]
    #[table_model(default(
        aps_quantity_kinds::value_declarations::table_name_id,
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
        #[same_as(aps_quantity_kinds::value_declarations::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Namespace of `organization_id`.
        #[same_as(aps_quantity_kinds::value_declarations::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[same_as(aps_quantity_kinds::value_declarations::organization_id)]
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
    impl ::diesel_builders::GetColumn<aps_quantity_kinds::value_declarations::owner_namespace_id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::procedure_template_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.procedure_template_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_quantity_kinds::value_declarations::owner_id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::procedure_template_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.procedure_template_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_quantity_kinds::value_declarations::namespace_id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_quantity_kinds::value_declarations::id>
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
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
            > + ::diesel_builders::SetColumn<::aps_quantity_kinds::value_declarations::owner_id>
            + ::diesel_builders::SetColumn<::aps_quantity_kinds::value_declarations::namespace_id>
            + ::diesel_builders::SetColumn<::aps_quantity_kinds::value_declarations::id>,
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
                ::aps_quantity_kinds::value_declarations::owner_namespace_id,
            >::set_column(self, key.procedure_template_namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_quantity_kinds::value_declarations::owner_id,
            >::set_column(self, key.procedure_template_id);
            ::diesel_builders::SetColumn::<
                ::aps_quantity_kinds::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_quantity_kinds::value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    impl From<ProcedureTemplateVariableKey> for ::aps_quantity_kinds::ValueDeclarationKey {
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
        ::aps_quantity_kinds::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_variables,
        ::aps_procedure_template_step_alternatives::variable_directions
    );
}
pub use procedure_template_variables_model::*;
pub mod slot_role_pairs_model {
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
    /// Which role a step's child slot may play towards the parent slot it is
    /// bound to, so the child's effect on the asset fits what the parent
    /// declares.
    #[diesel(primary_key(child_role_id, parent_role_id))]
    #[table_model(foreign_key((child_role_id), (::aps_slot_roles::slot_roles::id)))]
    #[table_model(foreign_key((parent_role_id), (::aps_slot_roles::slot_roles::id)))]
    #[diesel(table_name = slot_role_pairs)]
    pub struct SlotRolePair {
        /// Role of the child template's slot.
        child_role_id: String,
        /// Role of the parent template's slot.
        parent_role_id: String,
    }
    impl SlotRolePair {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> SlotRolePairKey {
            SlotRolePairKey {
                child_role_id: self.child_role_id.clone(),
                parent_role_id: self.parent_role_id.clone(),
            }
        }
    }
    /// The primary key of a row of `slot_role_pairs`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct SlotRolePairKey {
        /// The `child_role_id` column of the key.
        pub child_role_id: String,
        /// The `parent_role_id` column of the key.
        pub parent_role_id: String,
    }
    /// Sets the primary key of a `slot_role_pairs` row from one key on its
    /// builder.
    pub trait SetSlotRolePairKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SlotRolePairKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: SlotRolePairKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetSlotRolePairKey for T
    where
        T: ::diesel::associations::HasTable<Table = slot_role_pairs::table>
            + ::diesel_builders::SetColumn<slot_role_pairs::child_role_id>
            + ::diesel_builders::SetColumn<slot_role_pairs::parent_role_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: SlotRolePairKey) -> &mut Self {
            ::diesel_builders::SetColumn::<slot_role_pairs::child_role_id>::set_column(
                self,
                key.child_role_id,
            );
            ::diesel_builders::SetColumn::<slot_role_pairs::parent_role_id>::set_column(
                self,
                key.parent_role_id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<SlotRolePairKey>
        for (slot_role_pairs::child_role_id, slot_role_pairs::parent_role_id)
    {
        type Output = <(
            slot_role_pairs::child_role_id,
            slot_role_pairs::parent_role_id,
        ) as ::diesel::expression_methods::EqAll<(String, String)>>::Output;
        #[inline]
        fn eq_all(self, key: SlotRolePairKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.child_role_id, key.parent_role_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(slot_role_pairs, ::aps_slot_roles::slot_roles);
}
pub use slot_role_pairs_model::*;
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
