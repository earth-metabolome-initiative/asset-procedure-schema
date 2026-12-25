#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_templates;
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
                descendant_model_namespace_id,
                descendant_model_id,
                parent_model_namespace_id,
                parent_model_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::parent_model_namespace_id,
                ::aps_resources::asset_models::parent_model_id,
                ::aps_resources::asset_models::organization_namespace_id,
                ::aps_resources::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (ancestor_model_namespace_id, ancestor_model_id),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id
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
        pub fn ancestor_model_key(&self) -> ::aps_resources::AssetModelKey {
            ::aps_resources::AssetModelKey {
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
    /// Checks and sets the primary key of a `asset_model_ancestors` row from
    /// one key on its builder.
    pub trait TrySetAssetModelAncestorKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AssetModelAncestorKey,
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
            key: AssetModelAncestorKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelAncestorKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_model_ancestors::table>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::descendant_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::descendant_model_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::descendant_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_model_ancestors::descendant_model_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::ancestor_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_model_ancestors::ancestor_model_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AssetModelAncestorKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::descendant_model_namespace_id,
            >::try_set_column(self, key.descendant_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::descendant_model_id,
            >::try_set_column(self, key.descendant_model_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::try_set_column(self, key.ancestor_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_id,
            >::try_set_column(self, key.ancestor_model_id)?;
            Ok(self)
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
        fn ancestor_model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self;
        /// Sets `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        #[inline]
        #[must_use]
        fn ancestor_model_key(mut self, key: ::aps_resources::AssetModelKey) -> Self {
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
        fn ancestor_model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<asset_model_ancestors::ancestor_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `ancestor_model_namespace_id, ancestor_model_id`
    /// columns of a `asset_model_ancestors` row from one key on its builder.
    pub trait TrySetAssetModelAncestorAncestorModelKey: Sized {
        /// Checks and sets `ancestor_model_namespace_id`, `ancestor_model_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_ancestor_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `ancestor_model_namespace_id`, `ancestor_model_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_ancestor_model_key(
            mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_ancestor_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelAncestorAncestorModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::ancestor_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_model_ancestors::ancestor_model_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_ancestor_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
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
    /// Checks and sets the `parent_model_namespace_id, parent_model_id,
    /// ancestor_model_namespace_id, ancestor_model_id` columns of a
    /// `asset_model_ancestors` row from one key on its builder.
    pub trait TrySetAssetModelAncestorAssetModelAncestorKey: Sized {
        /// Checks and sets `parent_model_namespace_id`, `parent_model_id`,
        /// `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_asset_model_ancestor_key_ref(
            &mut self,
            key: AssetModelAncestorKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `parent_model_namespace_id`, `parent_model_id`,
        /// `ancestor_model_namespace_id`, `ancestor_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_asset_model_ancestor_key(
            mut self,
            key: AssetModelAncestorKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_asset_model_ancestor_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelAncestorAssetModelAncestorKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_model_ancestors::parent_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::parent_model_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_model_ancestors::ancestor_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::parent_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<asset_model_ancestors::parent_model_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_model_ancestors::ancestor_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_model_ancestors::ancestor_model_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_asset_model_ancestor_key_ref(
            &mut self,
            key: AssetModelAncestorKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::parent_model_namespace_id,
            >::try_set_column(self, key.descendant_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::parent_model_id,
            >::try_set_column(self, key.descendant_model_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_namespace_id,
            >::try_set_column(self, key.ancestor_model_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_model_ancestors::ancestor_model_id,
            >::try_set_column(self, key.ancestor_model_id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_model_ancestors, aps_resources::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_model_ancestors,
        ::aps_resources::asset_models
    );
}
pub use asset_model_ancestors_model::*;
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
                value_namespace_id,
                value_id,
                storage_id,
                resource_namespace_id,
                resource_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::values::namespace_id,
                ::aps_procedure_templates::values::id,
                ::aps_procedure_templates::values::storage_id,
                ::aps_procedure_templates::values::resource_namespace_id,
                ::aps_procedure_templates::values::resource_id,
                ::aps_procedure_templates::values::organization_namespace_id,
                ::aps_procedure_templates::values::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_value_namespace_id,
                parent_value_id,
                parent_storage_id,
                parent_resource_namespace_id,
                parent_resource_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::values::namespace_id,
                ::aps_procedure_templates::values::id,
                ::aps_procedure_templates::values::storage_id,
                ::aps_procedure_templates::values::resource_namespace_id,
                ::aps_procedure_templates::values::resource_id,
                ::aps_procedure_templates::values::organization_namespace_id,
                ::aps_procedure_templates::values::organization_id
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_value_inheritances,
        ::aps_procedure_templates::values
    );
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
    #[diesel(
        belongs_to(
            aps_procedure_templates::CatalogFunction,
            foreign_key = catalog_function_id
        )
    )]
    #[diesel(belongs_to(aps_procedure_templates::UnitRule, foreign_key = unit_rule_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (catalog_function_id),
            (::aps_procedure_templates::catalog_functions::id)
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
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::value_declarations::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::value_declarations::id>,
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
            + ::diesel_builders::TrySetColumn<catalog_function_parameters::namespace_id>
            + ::diesel_builders::TrySetColumn<catalog_function_parameters::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::value_declarations::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::value_declarations::id>,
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
                catalog_function_parameters::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<catalog_function_parameters::id>::try_set_column(
                self, key.id,
            )?;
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
        belongs_to(aps_procedure_templates::ValueKind, foreign_key = result_kind_id)
    )]
    #[diesel(
        belongs_to(aps_procedure_templates::CatalogFunctionUse, foreign_key = use_id)
    )]
    #[diesel(
        belongs_to(aps_procedure_templates::UnitRule, foreign_key = result_unit_rule_id)
    )]
    #[table_model(
        foreign_key((result_kind_id), (::aps_procedure_templates::value_kinds::id))
    )]
    #[table_model(
        foreign_key((use_id), (::aps_procedure_templates::catalog_function_uses::id))
    )]
    #[table_model(
        foreign_key((result_unit_rule_id), (::aps_procedure_templates::unit_rules::id))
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
        ::aps_procedure_templates::catalog_function_uses
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_functions,
        ::aps_procedure_templates::unit_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        catalog_functions,
        ::aps_procedure_templates::value_kinds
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
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::value_kind_id,
                ::aps_procedure_templates::value_declarations::storage_id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id,
                ::aps_procedure_templates::value_declarations::organization_namespace_id,
                ::aps_procedure_templates::value_declarations::organization_id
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
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id,
                ::aps_procedure_templates::value_declarations::organization_namespace_id,
                ::aps_procedure_templates::value_declarations::organization_id,
                ::aps_procedure_templates::value_declarations::archived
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
        ::aps_procedure_templates::value_declarations
    );
}
pub use declaration_choices_model::*;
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
    #[table_model(ancestors(aps_procedure_templates::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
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
                ::aps_procedure_templates::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::step_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_variable_namespace_id,
                child_variable_id,
                child_template_namespace_id,
                child_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(default(
        aps_procedure_templates::values::table_name_id,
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
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::values::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template of the step.
        #[same_as(aps_procedure_templates::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[same_as(aps_procedure_templates::values::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the step, which owns the value.
        #[same_as(aps_procedure_templates::values::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step passing the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative of the step receiving the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_variable_id`.
        #[same_as(aps_procedure_templates::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Input of the alternative receiving the value.
        #[same_as(aps_procedure_templates::values::declaration_id)]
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
        procedure_template_argument_values::child_variable_id
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::values::namespace_id>
        for ProcedureTemplateArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_argument_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::values::id>
        for ProcedureTemplateArgumentValue
    {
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
            ProcedureTemplateArgumentValueKey { namespace_id: self.namespace_id, id: self.id }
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
            + ::diesel_builders::SetColumn<procedure_template_argument_values::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_argument_values::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateArgumentValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_argument_values::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::values::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_argument_values` row from one key on its builder.
    pub trait TrySetProcedureTemplateArgumentValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateArgumentValueKey,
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
            key: ProcedureTemplateArgumentValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateArgumentValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_argument_values::table>
            + ::diesel_builders::TrySetColumn<procedure_template_argument_values::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_argument_values::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::values::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::values::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_argument_values::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_argument_values::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::values::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_procedure_templates::values::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateArgumentValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_argument_values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_argument_values::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::values::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<ProcedureTemplateArgumentValueKey> for ::aps_procedure_templates::ValueKey {
        #[inline]
        fn from(key: ProcedureTemplateArgumentValueKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateArgumentValueKey>
        for (
            procedure_template_argument_values::namespace_id,
            procedure_template_argument_values::id,
        )
    {
        type Output =
            <(
                procedure_template_argument_values::namespace_id,
                procedure_template_argument_values::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateArgumentValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_procedure_templates::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_procedure_templates::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_procedure_templates::values
    );
}
pub use procedure_template_argument_values_model::*;
pub mod procedure_template_call_bindings_model {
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
    /// Binds a variable of a template a step calls to a variable of the
    /// template the step belongs to.
    #[diesel(primary_key(namespace_id, id))]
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
                ::aps_procedure_templates::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::step_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_id
            )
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
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_variable_namespace_id,
                child_variable_id,
                child_template_namespace_id,
                child_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_variable_namespace_id,
                parent_variable_id,
                parent_template_namespace_id,
                parent_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_call_bindings)]
    pub struct ProcedureTemplateCallBinding {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the binding.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step calling the template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step calls, one of its alternatives.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_variable_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the called template.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_variable_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable of the template the step belongs to.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_variable_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_call_bindings::step_namespace_id,
        procedure_template_call_bindings::step_id,
        procedure_template_call_bindings::child_variable_namespace_id,
        procedure_template_call_bindings::child_variable_id,
        procedure_template_call_bindings::organization_namespace_id,
        procedure_template_call_bindings::organization_id
    );
    impl ProcedureTemplateCallBinding {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateCallBindingKey {
            ProcedureTemplateCallBindingKey { namespace_id: self.namespace_id, id: self.id }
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
            + ::diesel_builders::SetColumn<procedure_template_call_bindings::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_call_bindings::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateCallBindingKey) -> &mut Self {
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
        for (procedure_template_call_bindings::namespace_id, procedure_template_call_bindings::id)
    {
        type Output = <(
            procedure_template_call_bindings::namespace_id,
            procedure_template_call_bindings::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateCallBindingKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_procedure_templates::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_procedure_templates::value_declarations
    );
}
pub use procedure_template_call_bindings_model::*;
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
    #[table_model(ancestors(aps_procedure_templates::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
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
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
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
                ::aps_procedure_templates::procedure_template_constraints::namespace_id,
                ::aps_procedure_templates::procedure_template_constraints::id,
                ::aps_procedure_templates::procedure_template_constraints::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_constraints::procedure_template_id,
                ::aps_procedure_templates::procedure_template_constraints::catalog_function_id,
                ::aps_procedure_templates::procedure_template_constraints::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_constraints::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (constraint_namespace_id, constraint_id, position),
            (
                ::aps_procedure_templates::procedure_template_constraint_arguments::constraint_namespace_id,
                ::aps_procedure_templates::procedure_template_constraint_arguments::constraint_id,
                ::aps_procedure_templates::procedure_template_constraint_arguments::position
            )
        )
    )]
    #[table_model(
        foreign_key(
            (declaration_namespace_id, declaration_id, catalog_function_id, position),
            (
                ::aps_procedure_templates::catalog_function_parameters::namespace_id,
                ::aps_procedure_templates::catalog_function_parameters::id,
                ::aps_procedure_templates::catalog_function_parameters::catalog_function_id,
                ::aps_procedure_templates::catalog_function_parameters::position
            )
        )
    )]
    #[table_model(default(
        aps_procedure_templates::values::table_name_id,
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
        #[same_as(aps_procedure_templates::values::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[same_as(aps_procedure_templates::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[same_as(aps_procedure_templates::values::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the constraint, which owns the value.
        #[same_as(aps_procedure_templates::values::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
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
        /// Namespace of `declaration_id`.
        #[same_as(aps_procedure_templates::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_namespace_id: ::rosetta_uuid::Uuid,
        /// Parameter of the function at `position`.
        #[same_as(aps_procedure_templates::values::declaration_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_constraint_argument_values::constraint_namespace_id,
        procedure_template_constraint_argument_values::constraint_id,
        procedure_template_constraint_argument_values::position
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::values::namespace_id>
        for ProcedureTemplateConstraintArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_constraint_argument_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::values::id>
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
                procedure_template_constraint_argument_values::namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_constraint_argument_values::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateConstraintArgumentValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_constraint_argument_values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_constraint_argument_values::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::values::id>::set_column(
                self, key.id,
            );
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
                procedure_template_constraint_argument_values::namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_constraint_argument_values::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::values::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::values::id>,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::values::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_procedure_templates::values::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateConstraintArgumentValueKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_constraint_argument_values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_constraint_argument_values::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::values::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::values::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<ProcedureTemplateConstraintArgumentValueKey> for ::aps_procedure_templates::ValueKey {
        #[inline]
        fn from(key: ProcedureTemplateConstraintArgumentValueKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateConstraintArgumentValueKey>
        for (
            procedure_template_constraint_argument_values::namespace_id,
            procedure_template_constraint_argument_values::id,
        )
    {
        type Output =
            <(
                procedure_template_constraint_argument_values::namespace_id,
                procedure_template_constraint_argument_values::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateConstraintArgumentValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_argument_values,
        ::aps_procedure_templates::catalog_function_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_argument_values,
        ::aps_procedure_templates::procedure_template_constraint_arguments
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_argument_values,
        ::aps_procedure_templates::procedure_template_constraints
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_argument_values,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraint_argument_values,
        ::aps_procedure_templates::values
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
                ::aps_procedure_templates::procedure_template_constraints::namespace_id,
                ::aps_procedure_templates::procedure_template_constraints::id,
                ::aps_procedure_templates::procedure_template_constraints::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_constraints::procedure_template_id,
                ::aps_procedure_templates::procedure_template_constraints::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_constraints::organization_id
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
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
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
        ::aps_procedure_templates::procedure_template_constraints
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
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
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
        ::aps_procedure_templates::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_constraints,
        ::aps_procedure_templates::procedure_templates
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
            (
                derived_variable_namespace_id,
                derived_variable_id,
                resource_namespace_id,
                resource_id
            ),
            (
                ::aps_procedure_templates::procedure_template_derived_variables::variable_namespace_id,
                ::aps_procedure_templates::procedure_template_derived_variables::variable_id,
                ::aps_procedure_templates::procedure_template_derived_variables::resource_namespace_id,
                ::aps_procedure_templates::procedure_template_derived_variables::resource_id
            )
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
            (
                argument_variable_namespace_id,
                argument_variable_id,
                resource_namespace_id,
                resource_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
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
        ::aps_procedure_templates::procedure_template_derived_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_arguments,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_arguments,
        ::aps_procedure_templates::value_declarations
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
            aps_procedure_templates::CatalogFunction,
            foreign_key = catalog_function_id
        )
    )]
    #[diesel(primary_key(variable_namespace_id, variable_id))]
    #[table_model(
        foreign_key(
            (variable_namespace_id, variable_id, resource_namespace_id, resource_id),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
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
            (catalog_function_id),
            (::aps_procedure_templates::catalog_functions::id)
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
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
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
        ::aps_procedure_templates::catalog_functions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_derived_variables,
        ::aps_procedure_templates::value_declarations
    );
}
pub use procedure_template_derived_variables_model::*;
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
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                rule_namespace_id,
                rule_id,
                left_name,
                organization_namespace_id,
                organization_id
            ),
            (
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
                rule_namespace_id,
                rule_id,
                right_name,
                organization_namespace_id,
                organization_id
            ),
            (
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
            ProcedureTemplateRuleNumberPairKey { namespace_id: self.namespace_id, id: self.id }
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
            + ::diesel_builders::SetColumn<procedure_template_rule_number_pairs::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_rule_number_pairs::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateRuleNumberPairKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_rule_number_pairs::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_rule_number_pairs::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_rule_number_pairs` row from one key on its builder.
    pub trait TrySetProcedureTemplateRuleNumberPairKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateRuleNumberPairKey,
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
            key: ProcedureTemplateRuleNumberPairKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateRuleNumberPairKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_rule_number_pairs::table>
            + ::diesel_builders::TrySetColumn<procedure_template_rule_number_pairs::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_rule_number_pairs::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_rule_number_pairs::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_rule_number_pairs::id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateRuleNumberPairKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_rule_number_pairs::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_rule_number_pairs::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateRuleNumberPairKey>
        for (
            procedure_template_rule_number_pairs::namespace_id,
            procedure_template_rule_number_pairs::id,
        )
    {
        type Output =
            <(
                procedure_template_rule_number_pairs::namespace_id,
                procedure_template_rule_number_pairs::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateRuleNumberPairKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_rule_number_pairs,
        ::aps_procedure_templates::procedure_template_rule_reads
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
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (rule_namespace_id, rule_id, organization_namespace_id, organization_id),
            (
                ::aps_procedure_templates::procedure_template_rules::namespace_id,
                ::aps_procedure_templates::procedure_template_rules::id,
                ::aps_procedure_templates::procedure_template_rules::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_rules::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_rule_reads)]
    pub struct ProcedureTemplateRuleRead {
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
            ProcedureTemplateRuleReadKey { namespace_id: self.namespace_id, id: self.id }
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
            + ::diesel_builders::SetColumn<procedure_template_rule_reads::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_rule_reads::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateRuleReadKey) -> &mut Self {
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
    /// Checks and sets the primary key of a `procedure_template_rule_reads` row
    /// from one key on its builder.
    pub trait TrySetProcedureTemplateRuleReadKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateRuleReadKey,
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
            key: ProcedureTemplateRuleReadKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateRuleReadKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_rule_reads::table>
            + ::diesel_builders::TrySetColumn<procedure_template_rule_reads::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_rule_reads::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_rule_reads::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_rule_reads::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateRuleReadKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_rule_reads::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_rule_reads::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateRuleReadKey>
        for (procedure_template_rule_reads::namespace_id, procedure_template_rule_reads::id)
    {
        type Output = <(
            procedure_template_rule_reads::namespace_id,
            procedure_template_rule_reads::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateRuleReadKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_rule_reads,
        ::aps_procedure_templates::procedure_template_rules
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
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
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
        /// Text of the rule.
        expression: String,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_rules::namespace_id,
        procedure_template_rules::id,
        procedure_template_rules::organization_namespace_id,
        procedure_template_rules::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_rules::namespace_id,
        procedure_template_rules::id,
        procedure_template_rules::procedure_template_namespace_id,
        procedure_template_rules::procedure_template_id,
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
            ProcedureTemplateRuleKey { namespace_id: self.namespace_id, id: self.id }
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
            + ::diesel_builders::SetColumn<procedure_template_rules::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_rules::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateRuleKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_rules::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_rules::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_rules` row from
    /// one key on its builder.
    pub trait TrySetProcedureTemplateRuleKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateRuleKey,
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
            key: ProcedureTemplateRuleKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateRuleKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_rules::table>
            + ::diesel_builders::TrySetColumn<procedure_template_rules::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_rules::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_rules::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_template_rules::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateRuleKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_rules::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_rules::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateRuleKey>
        for (procedure_template_rules::namespace_id, procedure_template_rules::id)
    {
        type Output = <(
            procedure_template_rules::namespace_id,
            procedure_template_rules::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateRuleKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_rules,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_rules_model::*;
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
        step_namespace_id,
        step_id,
        parent_template_namespace_id,
        parent_template_id,
        child_slot_namespace_id,
        child_slot_id,
        organization_namespace_id,
        organization_id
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
                ::aps_procedure_templates::procedure_template_step_alternatives::step_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::step_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::parent_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::organization_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_procedure_templates::procedure_template_step_alternatives::child_template_organization_id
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
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_id,
                ::aps_procedure_templates::procedure_template_slots::role_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
            )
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
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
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
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_id,
                ::aps_procedure_templates::procedure_template_slots::role_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_organization_id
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
                ::aps_procedure_templates::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_procedure_templates::asset_model_ancestors::descendant_model_id,
                ::aps_procedure_templates::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_procedure_templates::asset_model_ancestors::ancestor_model_id,
                ::aps_procedure_templates::asset_model_ancestors::organization_namespace_id,
                ::aps_procedure_templates::asset_model_ancestors::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (child_role_id, parent_role_id),
            (
                ::aps_procedure_templates::slot_role_pairs::child_role_id,
                ::aps_procedure_templates::slot_role_pairs::parent_role_id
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
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                child_slot_namespace_id: self.child_slot_namespace_id,
                child_slot_id: self.child_slot_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
        /// Returns the key of the `slot_role_pairs` row that foreign key
        /// `procedure_template_slot_bindings (child_role_id, parent_role_id)
        /// REFERENCES slot_role_pairs (child_role_id, parent_role_id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn slot_role_pair_key(&self) -> ::aps_procedure_templates::SlotRolePairKey {
            ::aps_procedure_templates::SlotRolePairKey {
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
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `child_slot_namespace_id` column of the key.
        pub child_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// The `child_slot_id` column of the key.
        pub child_slot_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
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
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_slot_bindings::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_slot_bindings::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_slot_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_slot_id>
            + ::diesel_builders::SetColumn<
                procedure_template_slot_bindings::organization_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_slot_bindings::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateSlotBindingKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_slot_bindings::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_slot_namespace_id,
            >::set_column(self, key.child_slot_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_slot_id,
            >::set_column(self, key.child_slot_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateSlotBindingKey>
        for (
            procedure_template_slot_bindings::step_namespace_id,
            procedure_template_slot_bindings::step_id,
            procedure_template_slot_bindings::parent_template_namespace_id,
            procedure_template_slot_bindings::parent_template_id,
            procedure_template_slot_bindings::child_slot_namespace_id,
            procedure_template_slot_bindings::child_slot_id,
            procedure_template_slot_bindings::organization_namespace_id,
            procedure_template_slot_bindings::organization_id,
        )
    {
        type Output = <(
            procedure_template_slot_bindings::step_namespace_id,
            procedure_template_slot_bindings::step_id,
            procedure_template_slot_bindings::parent_template_namespace_id,
            procedure_template_slot_bindings::parent_template_id,
            procedure_template_slot_bindings::child_slot_namespace_id,
            procedure_template_slot_bindings::child_slot_id,
            procedure_template_slot_bindings::organization_namespace_id,
            procedure_template_slot_bindings::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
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
                    key.step_namespace_id,
                    key.step_id,
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.child_slot_namespace_id,
                    key.child_slot_id,
                    key.organization_namespace_id,
                    key.organization_id,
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
            key: ::aps_procedure_templates::SlotRolePairKey,
        ) -> &mut Self;
        /// Sets `child_role_id`, `parent_role_id` from `key`.
        #[inline]
        #[must_use]
        fn slot_role_pair_key(mut self, key: ::aps_procedure_templates::SlotRolePairKey) -> Self {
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
            key: ::aps_procedure_templates::SlotRolePairKey,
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
        ::aps_procedure_templates::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_templates::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_procedure_templates::slot_role_pairs
    );
}
pub use procedure_template_slot_bindings_model::*;
pub mod procedure_template_slots_model {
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
    /// A slot is a place in the procedure that assets fill, typed by the most
    /// general admissible asset model and by the role the assets play. A slot
    /// may name another slot of its template whose assets end up holding its
    /// assets, and another whose assets held them until the procedure took them
    /// out.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_procedure_templates::SlotRole, foreign_key = role_id))]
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
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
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
    #[table_model(foreign_key((role_id), (::aps_procedure_templates::slot_roles::id)))]
    #[table_model(
        foreign_key(
            (
                placed_into_slot_namespace_id,
                placed_into_slot_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedure_template_slots::namespace_id,
                procedure_template_slots::id,
                procedure_template_slots::procedure_template_namespace_id,
                procedure_template_slots::procedure_template_id,
                procedure_template_slots::organization_namespace_id,
                procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_from_slot_namespace_id,
                retrieved_from_slot_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedure_template_slots::namespace_id,
                procedure_template_slots::id,
                procedure_template_slots::procedure_template_namespace_id,
                procedure_template_slots::procedure_template_id,
                procedure_template_slots::organization_namespace_id,
                procedure_template_slots::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_slots)]
    pub struct ProcedureTemplateSlot {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the slot.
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
        /// Template declaring the slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Name, unique within the template.
        name: String,
        /// Free-text description of what fills the slot.
        description: Option<String>,
        /// Namespace of `asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Most general model the bound assets may have.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// What the procedure does to the bound assets.
        #[infallible]
        role_id: String,
        /// Fewest assets a completed procedure binds.
        #[table_model(database_default)]
        minimum_count: i32,
        /// Most assets a procedure binds. NULL leaves the number unbounded.
        #[infallible]
        maximum_count: Option<i32>,
        /// Whether a run left with fewer assets than `minimum_count`, once some
        /// failed, fails as a whole. Otherwise its performer binds another
        /// asset or goes on with fewer and a note.
        #[table_model(database_default)]
        #[infallible]
        shortfall_fails: bool,
        /// Namespace of `placed_into_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Slot whose assets hold this slot's assets once the procedure
        /// completes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        placed_into_slot_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `retrieved_from_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Slot whose assets held this slot's assets until the procedure took
        /// them out.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_slot_id: Option<::rosetta_uuid::Uuid>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::namespace_id,
        procedure_template_slots::id,
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::asset_model_namespace_id,
        procedure_template_slots::asset_model_id,
        procedure_template_slots::role_id,
        procedure_template_slots::organization_namespace_id,
        procedure_template_slots::organization_id,
        procedure_template_slots::asset_model_organization_namespace_id,
        procedure_template_slots::asset_model_organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::name,
        procedure_template_slots::organization_namespace_id,
        procedure_template_slots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::namespace_id,
        procedure_template_slots::id,
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::organization_namespace_id,
        procedure_template_slots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::namespace_id,
        procedure_template_slots::id,
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::asset_model_namespace_id,
        procedure_template_slots::asset_model_id,
        procedure_template_slots::role_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::namespace_id,
        procedure_template_slots::id,
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::asset_model_namespace_id,
        procedure_template_slots::asset_model_id,
        procedure_template_slots::role_id,
        procedure_template_slots::organization_namespace_id,
        procedure_template_slots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::namespace_id,
        procedure_template_slots::id,
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::placed_into_slot_namespace_id,
        procedure_template_slots::placed_into_slot_id,
        procedure_template_slots::organization_namespace_id,
        procedure_template_slots::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_slots::namespace_id,
        procedure_template_slots::id,
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::retrieved_from_slot_namespace_id,
        procedure_template_slots::retrieved_from_slot_id,
        procedure_template_slots::organization_namespace_id,
        procedure_template_slots::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_slots::name>
        for <procedure_template_slots::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_slots::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_slots::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_slots::description>
        for <procedure_template_slots::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_slots::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_slots::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_slots::minimum_count>
        for <procedure_template_slots::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(minimum_count: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if minimum_count < &0i32 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_slots::minimum_count::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_slots::table>
        for <procedure_template_slots::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(minimum_count), Some(maximum_count)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_slots::minimum_count,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_slots::maximum_count,
                    >>::may_get_column_ref(self),
                )
            {
                if (*maximum_count).zip(Some(1i32)).map(|(left, right)| left >= right)
                    == Some(false)
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[crate::procedure_template_slots::maximum_count::NAME],
                            "maximum_count >= 1",
                        ),
                    );
                }
                if maximum_count.as_ref().is_some_and(|maximum_count| maximum_count < minimum_count)
                {
                    return Err(
                        ::validation_errors::ValidationError::greater_than(
                            <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            crate::procedure_template_slots::maximum_count::NAME,
                            crate::procedure_template_slots::minimum_count::NAME,
                        ),
                    );
                }
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(placed_into_slot_namespace_id),
                Some(placed_into_slot_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::placed_into_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::placed_into_slot_id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*placed_into_slot_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*placed_into_slot_id)
                        .zip(Some(*id))
                        .map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_slots::placed_into_slot_namespace_id::NAME,
                            crate::procedure_template_slots::namespace_id::NAME,
                            crate::procedure_template_slots::placed_into_slot_id::NAME,
                            crate::procedure_template_slots::id::NAME,
                        ],
                        "(placed_into_slot_namespace_id <> namespace_id) OR (placed_into_slot_id <> id)",
                    ),
                );
            }
            if let (Some(placed_into_slot_namespace_id), Some(placed_into_slot_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::placed_into_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::placed_into_slot_id,
                >>::may_get_column_ref(self),
            ) && (*placed_into_slot_namespace_id).is_none() != (*placed_into_slot_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_slots::placed_into_slot_namespace_id::NAME,
                            crate::procedure_template_slots::placed_into_slot_id::NAME,
                        ],
                        "(placed_into_slot_namespace_id IS NULL) = (placed_into_slot_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(retrieved_from_slot_namespace_id),
                Some(retrieved_from_slot_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::retrieved_from_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::retrieved_from_slot_id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*retrieved_from_slot_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*retrieved_from_slot_id)
                        .zip(Some(*id))
                        .map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_slots::retrieved_from_slot_namespace_id::NAME,
                            crate::procedure_template_slots::namespace_id::NAME,
                            crate::procedure_template_slots::retrieved_from_slot_id::NAME,
                            crate::procedure_template_slots::id::NAME,
                        ],
                        "(retrieved_from_slot_namespace_id <> namespace_id) OR (retrieved_from_slot_id <> id)",
                    ),
                );
            }
            if let (Some(retrieved_from_slot_namespace_id), Some(retrieved_from_slot_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::retrieved_from_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::retrieved_from_slot_id,
                >>::may_get_column_ref(self),
            ) && (*retrieved_from_slot_namespace_id).is_none()
                != (*retrieved_from_slot_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_slots::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_slots::retrieved_from_slot_namespace_id::NAME,
                            crate::procedure_template_slots::retrieved_from_slot_id::NAME,
                        ],
                        "(retrieved_from_slot_namespace_id IS NULL) = (retrieved_from_slot_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateSlot {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateSlotKey {
            ProcedureTemplateSlotKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_slots`.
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
    pub struct ProcedureTemplateSlotKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_slots` row from one key on
    /// its builder.
    pub trait SetProcedureTemplateSlotKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateSlotKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateSlotKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateSlotKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_slots::table>
            + ::diesel_builders::SetColumn<procedure_template_slots::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_slots::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateSlotKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_slots::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_slots::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_slots` row from
    /// one key on its builder.
    pub trait TrySetProcedureTemplateSlotKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateSlotKey,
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
            key: ProcedureTemplateSlotKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateSlotKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_slots::table>
            + ::diesel_builders::TrySetColumn<procedure_template_slots::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_slots::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_slots::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_template_slots::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateSlotKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_slots::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_slots::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateSlotKey>
        for (procedure_template_slots::namespace_id, procedure_template_slots::id)
    {
        type Output = <(
            procedure_template_slots::namespace_id,
            procedure_template_slots::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateSlotKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slots,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slots,
        ::aps_procedure_templates::slot_roles
    );
}
pub use procedure_template_slots_model::*;
pub mod procedure_template_statements_model {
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
    /// What a template does for the samples of a step on a pause, a failure or
    /// a resume, stated for one step or, without a step, for every step of the
    /// template.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_procedure_templates::StepCase, foreign_key = case_id))]
    #[diesel(
        belongs_to(aps_procedure_templates::StatementAction, foreign_key = action_id)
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
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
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
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id,
                ::aps_procedure_templates::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(foreign_key((case_id), (::aps_procedure_templates::step_cases::id)))]
    #[table_model(
        foreign_key((action_id), (::aps_procedure_templates::statement_actions::id))
    )]
    #[table_model(
        foreign_key(
            (
                statement_step_namespace_id,
                statement_step_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id,
                ::aps_procedure_templates::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_statements)]
    pub struct ProcedureTemplateStatement {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the statement.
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
        /// Template stating the statement.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Step the statement covers, absent on the statement of the whole
        /// template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: Option<::rosetta_uuid::Uuid>,
        /// Case the statement answers.
        #[infallible]
        case_id: String,
        /// What the statement does.
        #[infallible]
        action_id: String,
        /// Instruction a person follows under the action `instruction`.
        instruction: Option<String>,
        /// Namespace of `statement_step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        statement_step_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Step taking the samples under the action `step`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        statement_step_id: Option<::rosetta_uuid::Uuid>,
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_statements::instruction>
        for <procedure_template_statements::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(instruction: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if instruction.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_statements::instruction::NAME,
                    ),
                );
            }
            if instruction.chars().count() > 65536usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_statements::instruction::NAME,
                        65536usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_statements::table>
        for <procedure_template_statements::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(step_namespace_id), Some(step_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::step_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::step_id,
                    >>::may_get_column_ref(self),
                )
                && (*step_namespace_id).is_none() != (*step_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_statements::step_namespace_id::NAME,
                            crate::procedure_template_statements::step_id::NAME,
                        ],
                        "(step_namespace_id IS NULL) = (step_id IS NULL)",
                    ),
                );
            }
            if let (Some(action_id), Some(instruction), Some(statement_step_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::action_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::instruction,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::statement_step_id,
                    >>::may_get_column_ref(self),
                )
            {
                if (action_id.as_str() == "instruction") != instruction.as_deref().is_some() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_statements::action_id::NAME,
                                crate::procedure_template_statements::instruction::NAME,
                            ],
                            "(action_id = 'instruction'::TEXT) = (instruction IS NOT NULL)",
                        ),
                    );
                }
                if (action_id.as_str() == "step") != (*statement_step_id).is_some() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::procedure_template_statements::action_id::NAME,
                                crate::procedure_template_statements::statement_step_id::NAME,
                            ],
                            "(action_id = 'step'::TEXT) = (statement_step_id IS NOT NULL)",
                        ),
                    );
                }
            }
            if let (Some(case_id), Some(action_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::case_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_statements::action_id,
                    >>::may_get_column_ref(self),
                )
                && !((action_id.as_str() != "lost") || (case_id.as_str() == "pause"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_statements::action_id::NAME,
                            crate::procedure_template_statements::case_id::NAME,
                        ],
                        "(action_id <> 'lost'::TEXT) OR (case_id = 'pause'::TEXT)",
                    ),
                );
            }
            if let (Some(statement_step_namespace_id), Some(statement_step_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_statements::statement_step_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_statements::statement_step_id,
                >>::may_get_column_ref(self),
            ) && (*statement_step_namespace_id).is_none() != (*statement_step_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_statements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_statements::statement_step_namespace_id::NAME,
                            crate::procedure_template_statements::statement_step_id::NAME,
                        ],
                        "(statement_step_namespace_id IS NULL) = (statement_step_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStatement {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStatementKey {
            ProcedureTemplateStatementKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_statements`.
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
    pub struct ProcedureTemplateStatementKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_statements` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateStatementKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStatementKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStatementKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStatementKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_statements::table>
            + ::diesel_builders::SetColumn<procedure_template_statements::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_statements::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStatementKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_statements::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_statements::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_statements` row
    /// from one key on its builder.
    pub trait TrySetProcedureTemplateStatementKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStatementKey,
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
            key: ProcedureTemplateStatementKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStatementKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_statements::table>
            + ::diesel_builders::TrySetColumn<procedure_template_statements::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_statements::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_statements::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_statements::id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStatementKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_statements::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_statements::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStatementKey>
        for (procedure_template_statements::namespace_id, procedure_template_statements::id)
    {
        type Output = <(
            procedure_template_statements::namespace_id,
            procedure_template_statements::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStatementKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_procedure_templates::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_procedure_templates::statement_actions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_procedure_templates::step_cases
    );
}
pub use procedure_template_statements_model::*;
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
        step_namespace_id,
        step_id,
        parent_template_namespace_id,
        parent_template_id,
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
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id,
                ::aps_procedure_templates::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::organization_id
            )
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
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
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
                child_template_organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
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
                rule_namespace_id,
                rule_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_rules::namespace_id,
                ::aps_procedure_templates::procedure_template_rules::id,
                ::aps_procedure_templates::procedure_template_rules::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_rules::procedure_template_id,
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
                step_namespace_id: self.step_namespace_id,
                step_id: self.step_id,
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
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
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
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
            + ::diesel_builders::SetColumn<procedure_template_step_alternatives::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_alternatives::step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_alternatives::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_alternatives::parent_template_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_alternatives::child_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_alternatives::child_template_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepAlternativeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::step_id,
            >::set_column(self, key.step_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::child_template_namespace_id,
            >::set_column(self, key.child_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_alternatives::child_template_id,
            >::set_column(self, key.child_template_id);
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_step_alternatives` row from one key on its builder.
    pub trait TrySetProcedureTemplateStepAlternativeKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepAlternativeKey,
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
            key: ProcedureTemplateStepAlternativeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStepAlternativeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_alternatives::table>
            + ::diesel_builders::TrySetColumn<procedure_template_step_alternatives::step_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_step_alternatives::step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_alternatives::parent_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_step_alternatives::parent_template_id,
            > + ::diesel_builders::TrySetColumn<
                procedure_template_step_alternatives::child_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_alternatives::child_template_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_alternatives::step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_alternatives::step_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_alternatives::parent_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_alternatives::parent_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_alternatives::child_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_alternatives::child_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepAlternativeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_alternatives::step_namespace_id,
            >::try_set_column(self, key.step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_alternatives::step_id,
            >::try_set_column(self, key.step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_alternatives::parent_template_namespace_id,
            >::try_set_column(self, key.parent_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_alternatives::parent_template_id,
            >::try_set_column(self, key.parent_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_alternatives::child_template_namespace_id,
            >::try_set_column(self, key.child_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_alternatives::child_template_id,
            >::try_set_column(self, key.child_template_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepAlternativeKey>
        for (
            procedure_template_step_alternatives::step_namespace_id,
            procedure_template_step_alternatives::step_id,
            procedure_template_step_alternatives::parent_template_namespace_id,
            procedure_template_step_alternatives::parent_template_id,
            procedure_template_step_alternatives::child_template_namespace_id,
            procedure_template_step_alternatives::child_template_id,
        )
    {
        type Output = <(
            procedure_template_step_alternatives::step_namespace_id,
            procedure_template_step_alternatives::step_id,
            procedure_template_step_alternatives::parent_template_namespace_id,
            procedure_template_step_alternatives::parent_template_id,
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
                    key.step_namespace_id,
                    key.step_id,
                    key.parent_template_namespace_id,
                    key.parent_template_id,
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
        ::aps_procedure_templates::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_alternatives,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_step_alternatives_model::*;
pub mod procedure_template_step_edges_model {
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
    /// The successor step starts only after the predecessor completes. A
    /// predecessor sits at a strictly lower position, so the steps of a parent
    /// form a DAG without a recursive check.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        predecessor_step_namespace_id,
        predecessor_step_id,
        parent_template_namespace_id,
        parent_template_id,
        successor_step_namespace_id,
        successor_step_id,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(
        foreign_key(
            (
                predecessor_step_namespace_id,
                predecessor_step_id,
                parent_template_namespace_id,
                parent_template_id,
                predecessor_position,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id,
                ::aps_procedure_templates::procedure_template_steps::position,
                ::aps_procedure_templates::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                successor_step_namespace_id,
                successor_step_id,
                parent_template_namespace_id,
                parent_template_id,
                successor_position,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_steps::namespace_id,
                ::aps_procedure_templates::procedure_template_steps::id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::parent_template_id,
                ::aps_procedure_templates::procedure_template_steps::position,
                ::aps_procedure_templates::procedure_template_steps::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_steps::organization_id
            )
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
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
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
    #[diesel(table_name = procedure_template_step_edges)]
    pub struct ProcedureTemplateStepEdge {
        /// Namespace of `predecessor_step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        predecessor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step that completes first.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        predecessor_step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `successor_step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        successor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step that starts after the predecessor completed.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        successor_step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template both steps belong to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Position of the predecessor, kept equal by the cascade.
        #[infallible]
        predecessor_position: i32,
        /// Position of the successor, kept equal by the cascade.
        #[infallible]
        successor_position: i32,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_step_edges::table>
        for <procedure_template_step_edges::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(predecessor_position), Some(successor_position)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_edges::predecessor_position,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_step_edges::successor_position,
                >>::may_get_column_ref(self),
            ) && predecessor_position >= successor_position
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_smaller_than(
                        <crate::procedure_template_step_edges::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_step_edges::predecessor_position::NAME,
                        crate::procedure_template_step_edges::successor_position::NAME,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStepEdge {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepEdgeKey {
            ProcedureTemplateStepEdgeKey {
                predecessor_step_namespace_id: self.predecessor_step_namespace_id,
                predecessor_step_id: self.predecessor_step_id,
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                successor_step_namespace_id: self.successor_step_namespace_id,
                successor_step_id: self.successor_step_id,
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_step_edges`.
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
    pub struct ProcedureTemplateStepEdgeKey {
        /// The `predecessor_step_namespace_id` column of the key.
        pub predecessor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `predecessor_step_id` column of the key.
        pub predecessor_step_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `successor_step_namespace_id` column of the key.
        pub successor_step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `successor_step_id` column of the key.
        pub successor_step_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_step_edges` row from one
    /// key on its builder.
    pub trait SetProcedureTemplateStepEdgeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepEdgeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepEdgeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepEdgeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_edges::table>
            + ::diesel_builders::SetColumn<
                procedure_template_step_edges::predecessor_step_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_edges::predecessor_step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_edges::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_edges::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::successor_step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::successor_step_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_edges::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepEdgeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::predecessor_step_namespace_id,
            >::set_column(self, key.predecessor_step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::predecessor_step_id,
            >::set_column(self, key.predecessor_step_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::successor_step_namespace_id,
            >::set_column(self, key.successor_step_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::successor_step_id,
            >::set_column(self, key.successor_step_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_edges::organization_id,
            >::set_column(self, key.organization_id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_step_edges` row
    /// from one key on its builder.
    pub trait TrySetProcedureTemplateStepEdgeKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepEdgeKey,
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
            key: ProcedureTemplateStepEdgeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStepEdgeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_edges::table>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_edges::predecessor_step_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::predecessor_step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_edges::parent_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::parent_template_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_edges::successor_step_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::successor_step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_edges::organization_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::predecessor_step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::predecessor_step_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::parent_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::parent_template_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::successor_step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::successor_step_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_edges::organization_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepEdgeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::predecessor_step_namespace_id,
            >::try_set_column(self, key.predecessor_step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::predecessor_step_id,
            >::try_set_column(self, key.predecessor_step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::parent_template_namespace_id,
            >::try_set_column(self, key.parent_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::parent_template_id,
            >::try_set_column(self, key.parent_template_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::successor_step_namespace_id,
            >::try_set_column(self, key.successor_step_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::successor_step_id,
            >::try_set_column(self, key.successor_step_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::organization_namespace_id,
            >::try_set_column(self, key.organization_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_step_edges::organization_id,
            >::try_set_column(self, key.organization_id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepEdgeKey>
        for (
            procedure_template_step_edges::predecessor_step_namespace_id,
            procedure_template_step_edges::predecessor_step_id,
            procedure_template_step_edges::parent_template_namespace_id,
            procedure_template_step_edges::parent_template_id,
            procedure_template_step_edges::successor_step_namespace_id,
            procedure_template_step_edges::successor_step_id,
            procedure_template_step_edges::organization_namespace_id,
            procedure_template_step_edges::organization_id,
        )
    {
        type Output = <(
            procedure_template_step_edges::predecessor_step_namespace_id,
            procedure_template_step_edges::predecessor_step_id,
            procedure_template_step_edges::parent_template_namespace_id,
            procedure_template_step_edges::parent_template_id,
            procedure_template_step_edges::successor_step_namespace_id,
            procedure_template_step_edges::successor_step_id,
            procedure_template_step_edges::organization_namespace_id,
            procedure_template_step_edges::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepEdgeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.predecessor_step_namespace_id,
                    key.predecessor_step_id,
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.successor_step_namespace_id,
                    key.successor_step_id,
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_edges,
        ::aps_procedure_templates::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_edges,
        ::aps_procedure_templates::procedure_templates
    );
}
pub use procedure_template_step_edges_model::*;
pub mod procedure_template_steps_model {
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
    /// A step runs a published child template inside a parent template, one of
    /// its alternatives. The same child may run in several steps of one parent,
    /// told apart by the step name. Steps with equal `position` may run in
    /// parallel. A step with a flow slot partitions the assets the parent binds
    /// there among its runs, and decides per asset whether a repeated step runs
    /// again.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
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
                flow_slot_namespace_id,
                flow_slot_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                for_each_variable_namespace_id,
                for_each_variable_id,
                for_each_variable_value_kind_id,
                for_each_variable_storage_id,
                parent_template_namespace_id,
                parent_template_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::value_kind_id,
                ::aps_procedure_templates::value_declarations::storage_id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                decision_rule_namespace_id,
                decision_rule_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_rules::namespace_id,
                ::aps_procedure_templates::procedure_template_rules::id,
                ::aps_procedure_templates::procedure_template_rules::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_rules::procedure_template_id,
                ::aps_procedure_templates::procedure_template_rules::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_rules::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                failure_rule_namespace_id,
                failure_rule_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_rules::namespace_id,
                ::aps_procedure_templates::procedure_template_rules::id,
                ::aps_procedure_templates::procedure_template_rules::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_rules::procedure_template_id,
                ::aps_procedure_templates::procedure_template_rules::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_rules::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_template_steps)]
    pub struct ProcedureTemplateStep {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the step.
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
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Name, unique within the parent template.
        name: String,
        /// What the step achieves within the parent.
        description: Option<String>,
        /// Suggested order of the step. A predecessor sits at a strictly lower
        /// position.
        position: i32,
        /// An optional step may be left without a completed procedure.
        #[table_model(database_default)]
        #[infallible]
        optional: bool,
        /// Namespace of `flow_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flow_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent slot whose assets flow through the step, each bound by one
        /// run of the step at a time, and up to the bound child slot's maximum
        /// per run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flow_slot_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `for_each_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Collection variable of the parent template whose assets run the
        /// step, one sample or one load per run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        for_each_variable_id: Option<::rosetta_uuid::Uuid>,
        /// Kind of `for_each_variable_id`, `asset_collection` where it is
        /// named.
        #[table_model(generated)]
        for_each_variable_value_kind_id: Option<String>,
        /// Storage of `for_each_variable_id`, `asset_collection` where it is
        /// named.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        for_each_variable_storage_id: Option<::aps_public_value_storage::ValueStorage>,
        /// Whether every asset runs the step again until a decision says done.
        #[table_model(database_default)]
        #[infallible]
        repeated: bool,
        /// Namespace of `decision_rule_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_rule_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Rule true when an asset runs the step again. The device evaluates it
        /// and proposes the decision.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decision_rule_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `failure_rule_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        failure_rule_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Rule true when a sample ready at the step fails there. The device
        /// evaluates it and proposes the failure decision.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        failure_rule_id: Option<::rosetta_uuid::Uuid>,
        /// Whether the performer may decide otherwise than the rule proposes.
        #[table_model(database_default)]
        #[infallible]
        decision_overridable: bool,
        /// Whether a run starts only once every asset of the batch closed at
        /// the predecessor steps, instead of each asset as it arrives.
        #[table_model(database_default)]
        #[infallible]
        waits_for_batch: bool,
        /// Whether the parent completes only once the step closed.
        #[table_model(database_default)]
        #[infallible]
        blocking: bool,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::name,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::position,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_template_steps::name>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_steps::description>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedure_template_steps::position>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(position: &i32) -> Result<(), Self::Error> {
            use diesel::Column;
            if position < &0i32 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::procedure_template_steps::position::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedure_template_steps::table>
        for <procedure_template_steps::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(flow_slot_namespace_id), Some(flow_slot_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::flow_slot_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::flow_slot_id,
                    >>::may_get_column_ref(self),
                )
                && (*flow_slot_namespace_id).is_none() != (*flow_slot_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::flow_slot_namespace_id::NAME,
                            crate::procedure_template_steps::flow_slot_id::NAME,
                        ],
                        "(flow_slot_namespace_id IS NULL) = (flow_slot_id IS NULL)",
                    ),
                );
            }
            if let (Some(for_each_variable_namespace_id), Some(for_each_variable_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::for_each_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::for_each_variable_id,
                >>::may_get_column_ref(self),
            ) && (*for_each_variable_namespace_id).is_none() != (*for_each_variable_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::for_each_variable_namespace_id::NAME,
                            crate::procedure_template_steps::for_each_variable_id::NAME,
                        ],
                        "(for_each_variable_namespace_id IS NULL) = (for_each_variable_id IS NULL)",
                    ),
                );
            }
            if let (Some(decision_rule_namespace_id), Some(decision_rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::decision_rule_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::decision_rule_id,
                >>::may_get_column_ref(self),
            ) && (*decision_rule_namespace_id).is_none() != (*decision_rule_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::decision_rule_namespace_id::NAME,
                            crate::procedure_template_steps::decision_rule_id::NAME,
                        ],
                        "(decision_rule_namespace_id IS NULL) = (decision_rule_id IS NULL)",
                    ),
                );
            }
            if let (Some(repeated), Some(decision_rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::repeated,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::decision_rule_id,
                >>::may_get_column_ref(self),
            ) && !((*decision_rule_id).is_none() || *repeated)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::decision_rule_id::NAME,
                            crate::procedure_template_steps::repeated::NAME,
                        ],
                        "(decision_rule_id IS NULL) OR repeated",
                    ),
                );
            }
            if let (Some(failure_rule_namespace_id), Some(failure_rule_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::failure_rule_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::failure_rule_id,
                >>::may_get_column_ref(self),
            ) && (*failure_rule_namespace_id).is_none() != (*failure_rule_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::failure_rule_namespace_id::NAME,
                            crate::procedure_template_steps::failure_rule_id::NAME,
                        ],
                        "(failure_rule_namespace_id IS NULL) = (failure_rule_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplateStep {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateStepKey {
            ProcedureTemplateStepKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_template_steps`.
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
    pub struct ProcedureTemplateStepKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_steps` row from one key on
    /// its builder.
    pub trait SetProcedureTemplateStepKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateStepKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateStepKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_steps::table>
            + ::diesel_builders::SetColumn<procedure_template_steps::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_steps::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_template_steps::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_template_steps::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_template_steps` row from
    /// one key on its builder.
    pub trait TrySetProcedureTemplateStepKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepKey,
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
            key: ProcedureTemplateStepKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStepKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_steps::table>
            + ::diesel_builders::TrySetColumn<procedure_template_steps::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_steps::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_template_steps::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_template_steps::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_steps::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_steps::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateStepKey>
        for (procedure_template_steps::namespace_id, procedure_template_steps::id)
    {
        type Output = <(
            procedure_template_steps::namespace_id,
            procedure_template_steps::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateStepKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_procedure_templates::procedure_template_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_procedure_templates::value_declarations
    );
}
pub use procedure_template_steps_model::*;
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
    #[table_model(ancestors(aps_procedure_templates::value_declarations))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(
            aps_procedure_templates::VariableDirection,
            foreign_key = direction_id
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
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key((direction_id), (::aps_procedure_templates::variable_directions::id))
    )]
    #[table_model(
        foreign_key(
            (
                previous_of_variable_namespace_id,
                previous_of_variable_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id,
                ::aps_procedure_templates::value_declarations::organization_namespace_id,
                ::aps_procedure_templates::value_declarations::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_procedure_templates::value_declarations::table_name_id,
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
        /// Archive state copied from the declaration this row specialises.
        #[same_as(aps_procedure_templates::value_declarations::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Namespace of `procedure_template_id`.
        #[same_as(aps_procedure_templates::value_declarations::resource_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template declaring the variable, which owns the declaration.
        #[same_as(aps_procedure_templates::value_declarations::resource_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::value_declarations::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[same_as(aps_procedure_templates::value_declarations::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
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
    impl ::diesel_builders::GetColumn<aps_procedure_templates::value_declarations::namespace_id>
        for ProcedureTemplateVariable
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_variables::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::value_declarations::id>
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
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::value_declarations::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::value_declarations::id>,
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
                ::aps_procedure_templates::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::value_declarations::id,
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
                ::aps_procedure_templates::value_declarations::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::value_declarations::id>,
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
            key: ProcedureTemplateVariableKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_variables::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedure_template_variables::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::value_declarations::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::value_declarations::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<ProcedureTemplateVariableKey> for ::aps_procedure_templates::ValueDeclarationKey {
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_variables,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_variables,
        ::aps_procedure_templates::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_variables,
        ::aps_procedure_templates::variable_directions
    );
}
pub use procedure_template_variables_model::*;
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
            aps_procedure_templates::ProcedureTemplateState,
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
        ::aps_procedure_templates::procedure_template_states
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
    #[table_model(
        foreign_key((child_role_id), (::aps_procedure_templates::slot_roles::id))
    )]
    #[table_model(
        foreign_key((parent_role_id), (::aps_procedure_templates::slot_roles::id))
    )]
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        slot_role_pairs,
        ::aps_procedure_templates::slot_roles
    );
}
pub use slot_role_pairs_model::*;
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
pub mod statement_actions_model {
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
    /// What a statement does when its case arises.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = statement_actions)]
    pub struct StatementAction {
        /// Action name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<statement_actions::id>
        for <statement_actions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::statement_actions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::statement_actions::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::statement_actions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::statement_actions::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use statement_actions_model::*;
pub mod step_cases_model {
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
    /// Case of a step that a statement of its template answers.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = step_cases)]
    pub struct StepCase {
        /// Case name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<step_cases::id>
        for <step_cases::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::step_cases::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::step_cases::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::step_cases::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::step_cases::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use step_cases_model::*;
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
            aps_procedure_templates::RangeEnforcement,
            foreign_key = range_enforcement_id
        )
    )]
    #[diesel(belongs_to(aps_procedure_templates::SlotRole, foreign_key = role_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                resource_namespace_id,
                resource_id,
                archived
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::archived
            )
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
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
            (quantity_kind_id, ucum_code),
            (
                ::aps_procedure_templates::quantity_kinds::id,
                ::aps_procedure_templates::quantity_kinds::ucum_code
            )
        )
    )]
    #[table_model(
        foreign_key(
            (range_enforcement_id),
            (::aps_procedure_templates::range_enforcements::id)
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
    #[table_model(foreign_key((role_id), (::aps_procedure_templates::slot_roles::id)))]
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
        ::aps_procedure_templates::quantity_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_procedure_templates::range_enforcements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(value_declarations, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_procedure_templates::slot_roles
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_resources::table_names
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_declarations,
        ::aps_procedure_templates::value_kinds
    );
}
pub use value_declarations_model::*;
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
            (value_namespace_id, value_id, resource_namespace_id, resource_id),
            (
                ::aps_procedure_templates::values::namespace_id,
                ::aps_procedure_templates::values::id,
                ::aps_procedure_templates::values::resource_namespace_id,
                ::aps_procedure_templates::values::resource_id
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
    ::diesel::allow_tables_to_appear_in_same_query!(value_deviations, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(
        value_deviations,
        ::aps_procedure_templates::values
    );
}
pub use value_deviations_model::*;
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
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key(
            (declaration_namespace_id, declaration_id, value_kind_id, storage_id),
            (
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
                declaration_namespace_id,
                declaration_id,
                value_kind_id,
                storage_id,
                declaration_resource_namespace_id,
                declaration_resource_id
            ),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::value_kind_id,
                ::aps_procedure_templates::value_declarations::storage_id,
                ::aps_procedure_templates::value_declarations::resource_namespace_id,
                ::aps_procedure_templates::value_declarations::resource_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (declaration_namespace_id, declaration_id, role_id),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::role_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (declaration_namespace_id, declaration_id, maximum_length),
            (
                ::aps_procedure_templates::value_declarations::namespace_id,
                ::aps_procedure_templates::value_declarations::id,
                ::aps_procedure_templates::value_declarations::maximum_length
            )
        )
    )]
    #[table_model(
        foreign_key(
            (declaration_namespace_id, declaration_id, clock_checked),
            (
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
                ::aps_resources::assets::namespace_id,
                ::aps_resources::assets::id,
                ::aps_resources::assets::model_namespace_id,
                ::aps_resources::assets::model_id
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
        /// Namespace of `declaration_resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_resource_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Resource owning the declaration, absent for a parameter of a catalog
        /// function.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_resource_id: Option<::rosetta_uuid::Uuid>,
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
        values::namespace_id,
        values::id,
        values::table_name_id
    );
    ::diesel_builders::prelude::unique_index!(values::namespace_id, values::id, values::storage_id);
    ::diesel_builders::prelude::unique_index!(
        values::namespace_id,
        values::id,
        values::resource_namespace_id,
        values::resource_id
    );
    ::diesel_builders::prelude::unique_index!(
        values::namespace_id,
        values::id,
        values::resource_namespace_id,
        values::resource_id,
        values::organization_namespace_id,
        values::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        values::namespace_id,
        values::id,
        values::storage_id,
        values::resource_namespace_id,
        values::resource_id,
        values::organization_namespace_id,
        values::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        values::namespace_id,
        values::id,
        values::organization_namespace_id,
        values::organization_id,
        values::declaration_namespace_id,
        values::declaration_id,
        values::resource_namespace_id,
        values::resource_id
    );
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
            if let (
                Some(declaration_resource_namespace_id),
                Some(declaration_resource_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    values::declaration_resource_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::declaration_resource_id,
                >>::may_get_column_ref(self),
            )
                && (*declaration_resource_namespace_id).is_none()
                    != (*declaration_resource_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::values::declaration_resource_namespace_id::NAME,
                            crate::values::declaration_resource_id::NAME,
                        ],
                        "(declaration_resource_namespace_id IS NULL) = (declaration_resource_id IS NULL)",
                    ),
                );
            }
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
            ValueKey { namespace_id: self.namespace_id, id: self.id }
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
            + ::diesel_builders::SetColumn<values::namespace_id>
            + ::diesel_builders::SetColumn<values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ValueKey) -> &mut Self {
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
            + ::diesel_builders::TrySetColumn<values::namespace_id>
            + ::diesel_builders::TrySetColumn<values::id>,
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
            ::diesel_builders::TrySetColumn::<values::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<values::id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ValueKey> for (values::namespace_id, values::id) {
        type Output = <(values::namespace_id, values::id) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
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
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_resources::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_resources::table_names);
    ::diesel::allow_tables_to_appear_in_same_query!(
        values,
        ::aps_procedure_templates::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_procedure_templates::value_kinds);
}
pub use values_model::*;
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
