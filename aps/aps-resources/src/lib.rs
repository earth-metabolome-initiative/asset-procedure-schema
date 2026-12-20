#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_resources;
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
                Some(parent_model_id),
                Some(descendant_model_namespace_id),
                Some(descendant_model_id),
                Some(ancestor_model_namespace_id),
                Some(ancestor_model_id),
            ) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        asset_model_ancestors::parent_model_id,
                    >>::may_get_column_ref(self),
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
                        "(parent_model_id IS NULL) = ((descendant_model_namespace_id, descendant_model_id) = (ancestor_model_namespace_id, ancestor_model_id))",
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_model_ancestors,
        ::aps_resources::asset_models
    );
}
pub use asset_model_ancestors_model::*;
pub mod asset_models_model {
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
    /// Asset models describe kinds of things (a tube model, a balance model, a
    /// plant species), assets are the tracked things themselves. Both are
    /// connetto `resources` of kind `'ownable'` living in one project, whose
    /// name is unique within that project.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_resources::TableName, foreign_key = table_name_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(
        foreign_key(
            (parent_model_namespace_id, parent_model_id),
            (asset_models::namespace_id, asset_models::id)
        )
    )]
    #[table_model(
        foreign_key(
            (parent_model_namespace_id, parent_model_id, parent_model_archived),
            (asset_models::namespace_id, asset_models::id, asset_models::archived)
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = asset_models)]
    pub struct AssetModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the connetto `resource` of kind `'ownable'` this model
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
        #[same_as(aps_resources::resources::parent_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto project holding the model.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Most concrete APS table holding this model.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Name, unique within the project.
        name: String,
        /// Free-text description.
        description: Option<String>,
        /// Namespace of `parent_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// More general model this one specialises. Immutable, so the rows of
        /// `asset_model_ancestors` never go stale.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_id: Option<::rosetta_uuid::Uuid>,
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
        /// Archive state of the row named by `parent_model_id`.
        #[table_model(database_default)]
        #[infallible]
        parent_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        asset_models::project_namespace_id,
        asset_models::project_id,
        asset_models::name
    );
    ::diesel_builders::prelude::unique_index!(
        asset_models::namespace_id,
        asset_models::id,
        asset_models::project_namespace_id,
        asset_models::project_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_models::namespace_id,
        asset_models::id,
        asset_models::organization_namespace_id,
        asset_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_models::namespace_id,
        asset_models::id,
        asset_models::parent_model_namespace_id,
        asset_models::parent_model_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_models::namespace_id,
        asset_models::id,
        asset_models::parent_model_namespace_id,
        asset_models::parent_model_id,
        asset_models::organization_namespace_id,
        asset_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_models::namespace_id,
        asset_models::id,
        asset_models::archived
    );
    impl ::diesel_builders::ValidateColumn<asset_models::name>
        for <asset_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_models::name::NAME,
                ));
            }
            if name.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_models::name::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<asset_models::description>
        for <asset_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_models::description::NAME,
                ));
            }
            if description.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_models::description::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<asset_models::kind>
        for <asset_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::asset_models::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<asset_models::table>
        for <asset_models::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(parent_model_namespace_id), Some(parent_model_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_id,
                >>::may_get_column_ref(self),
            ) && (*parent_model_namespace_id).is_none() != (*parent_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_models::parent_model_namespace_id::NAME,
                            crate::asset_models::parent_model_id::NAME,
                        ],
                        "(parent_model_namespace_id IS NULL) = (parent_model_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(parent_model_namespace_id),
                Some(parent_model_id),
                Some(namespace_id),
                Some(id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*parent_model_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*parent_model_id).zip(Some(*id)).map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_models::parent_model_namespace_id::NAME,
                            crate::asset_models::namespace_id::NAME,
                            crate::asset_models::parent_model_id::NAME,
                            crate::asset_models::id::NAME,
                        ],
                        "(parent_model_namespace_id, parent_model_id) <> (namespace_id, id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for AssetModel {
        fn get_column_ref(
            &self,
        ) -> &<asset_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for AssetModel {
        fn get_column_ref(
            &self,
        ) -> &<asset_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl AssetModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetModelKey {
            AssetModelKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `asset_models (parent_model_namespace_id, parent_model_id)
        /// REFERENCES asset_models (namespace_id, id)` references, or `None`
        /// while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn parent_model_key(&self) -> Option<AssetModelKey> {
            Some(AssetModelKey {
                namespace_id: self.parent_model_namespace_id?,
                id: self.parent_model_id?,
            })
        }
    }
    /// The primary key of a row of `asset_models`.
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
    pub struct AssetModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_models` row from one key on its
    /// builder.
    pub trait SetAssetModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_models::table>
            + ::diesel_builders::SetColumn<asset_models::namespace_id>
            + ::diesel_builders::SetColumn<asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_models::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `asset_models` row from one key on
    /// its builder.
    pub trait TrySetAssetModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AssetModelKey,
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
            key: AssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_models::table>
            + ::diesel_builders::TrySetColumn<asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_models::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_models::id>>::Error>,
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
            key: AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_models::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<AssetModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: AssetModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetModelKey>
        for (asset_models::namespace_id, asset_models::id)
    {
        type Output = <(
            asset_models::namespace_id,
            asset_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AssetModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `parent_model_namespace_id, parent_model_id` columns of a
    /// `asset_models` row from one key on its builder.
    pub trait SetAssetModelParentModelKey: Sized {
        /// Sets `parent_model_namespace_id`, `parent_model_id` from `key`.
        fn parent_model_key_ref(&mut self, key: AssetModelKey) -> &mut Self;
        /// Sets `parent_model_namespace_id`, `parent_model_id` from `key`.
        #[inline]
        #[must_use]
        fn parent_model_key(mut self, key: AssetModelKey) -> Self {
            self.parent_model_key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelParentModelKey for T
    where
        T: ::diesel_builders::SetColumn<asset_models::parent_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_models::parent_model_id>,
    {
        #[inline]
        fn parent_model_key_ref(&mut self, key: AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_models::parent_model_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_models::parent_model_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `parent_model_namespace_id, parent_model_id` columns
    /// of a `asset_models` row from one key on its builder.
    pub trait TrySetAssetModelParentModelKey: Sized {
        /// Checks and sets `parent_model_namespace_id`, `parent_model_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_parent_model_key_ref(
            &mut self,
            key: AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `parent_model_namespace_id`, `parent_model_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_parent_model_key(
            mut self,
            key: AssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_parent_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelParentModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_models::parent_model_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_models::parent_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_models::parent_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                asset_models::parent_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_parent_model_key_ref(
            &mut self,
            key: AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_models::parent_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                asset_models::parent_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_models, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(asset_models, ::aps_resources::table_names);
}
pub use asset_models_model::*;
pub mod brands_model {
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
    /// Project-scoped brand catalog.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_resources::TableName, foreign_key = table_name_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = brands)]
    pub struct Brand {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Resource identity.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::resources::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::resources::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `project_id`.
        #[same_as(aps_resources::resources::parent_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_namespace_id: ::rosetta_uuid::Uuid,
        /// Project containing this ownable.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Concrete APS table holding this row.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Brand display name.
        name: String,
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
    }
    ::diesel_builders::prelude::unique_index!(
        brands::project_namespace_id,
        brands::project_id,
        brands::name
    );
    ::diesel_builders::prelude::unique_index!(brands::namespace_id, brands::id, brands::archived);
    impl ::diesel_builders::ValidateColumn<brands::table_name_id>
        for <brands::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            table_name_id: &::aps_public_table_kind::TableKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *table_name_id != ::aps_public_table_kind::TableKind::Brands {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::brands::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::brands::table_name_id::NAME],
                    "table_name_id = 'brands'::public.table_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<brands::name>
        for <brands::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::brands::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::brands::name::NAME,
                ));
            }
            if name.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::brands::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::brands::name::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<brands::kind>
        for <brands::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::brands::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::brands::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Brand {
        fn get_column_ref(
            &self,
        ) -> &<brands::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Brand {
        fn get_column_ref(&self) -> &<brands::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Brand {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> BrandKey {
            BrandKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `brands`.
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
    pub struct BrandKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `brands` row from one key on its builder.
    pub trait SetBrandKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: BrandKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: BrandKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetBrandKey for T
    where
        T: ::diesel::associations::HasTable<Table = brands::table>
            + ::diesel_builders::SetColumn<brands::namespace_id>
            + ::diesel_builders::SetColumn<brands::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: BrandKey) -> &mut Self {
            ::diesel_builders::SetColumn::<brands::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<brands::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `brands` row from one key on its
    /// builder.
    pub trait TrySetBrandKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: BrandKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(mut self, key: BrandKey) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBrandKey for T
    where
        T: ::diesel::associations::HasTable<Table = brands::table>
            + ::diesel_builders::TrySetColumn<brands::namespace_id>
            + ::diesel_builders::TrySetColumn<brands::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<brands::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<brands::id>>::Error>,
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
            key: BrandKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<brands::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<brands::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<BrandKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: BrandKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<BrandKey> for (brands::namespace_id, brands::id) {
        type Output = <(brands::namespace_id, brands::id) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: BrandKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(brands, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(brands, ::aps_resources::table_names);
}
pub use brands_model::*;
pub mod container_compatibility_rules_model {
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
    /// Rule set that defines which physical asset models can be contained by a
    /// specific container model and in what quantity.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_resources::TableName, foreign_key = table_name_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(
        foreign_key(
            (container_model_namespace_id, container_model_id),
            (
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (contained_asset_model_namespace_id, contained_asset_model_id),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                container_model_namespace_id,
                container_model_id,
                project_namespace_id,
                project_id
            ),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::project_namespace_id,
                ::aps_resources::asset_models::project_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                container_model_namespace_id,
                container_model_id,
                container_model_archived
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
    #[table_model(
        foreign_key(
            (container_model_namespace_id, container_model_id, container_model_archived),
            (
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id,
                ::aps_resources::container_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                contained_asset_model_namespace_id,
                contained_asset_model_id,
                contained_asset_model_archived
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = container_compatibility_rules)]
    pub struct ContainerCompatibilityRule {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable rule identifier inherited from its `resources` row of kind
        /// `'ownable'`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::resources::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::resources::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `project_id`.
        #[same_as(aps_resources::resources::parent_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_namespace_id: ::rosetta_uuid::Uuid,
        /// Project containing this ownable, the container model's project.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Concrete APS table holding this row.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Container model that receives contained assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `contained_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Physical asset model allowed inside the container model.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_asset_model_id: ::rosetta_uuid::Uuid,
        /// Maximum allowed count of `contained_asset_model_id` in the
        /// container.
        #[table_model(database_default)]
        quantity: i16,
        /// Whether a template slot or a placement relies on the rule, which
        /// then keeps its quantity and stays.
        #[table_model(database_default)]
        #[infallible]
        in_use: bool,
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
        /// Archive state of the row named by `container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        container_model_archived: bool,
        /// Archive state of the row named by `contained_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        contained_asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        container_compatibility_rules::container_model_namespace_id,
        container_compatibility_rules::container_model_id,
        container_compatibility_rules::project_namespace_id,
        container_compatibility_rules::project_id,
        container_compatibility_rules::contained_asset_model_namespace_id,
        container_compatibility_rules::contained_asset_model_id
    );
    impl ::diesel_builders::ValidateColumn<container_compatibility_rules::table_name_id>
        for <container_compatibility_rules::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            table_name_id: &::aps_public_table_kind::TableKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *table_name_id != ::aps_public_table_kind::TableKind::ContainerCompatibilityRules {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::container_compatibility_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::container_compatibility_rules::table_name_id::NAME],
                        "table_name_id = 'container_compatibility_rules'::public.table_kind",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<container_compatibility_rules::quantity>
        for <container_compatibility_rules::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(quantity: &i16) -> Result<(), Self::Error> {
            use diesel::Column;
            if quantity <= &0i16 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::container_compatibility_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::container_compatibility_rules::quantity::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<container_compatibility_rules::kind>
        for <container_compatibility_rules::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::container_compatibility_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::container_compatibility_rules::kind::NAME],
                        "kind = 'ownable'::authz.resource_kind",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<container_compatibility_rules::table>
        for <container_compatibility_rules::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(container_model_namespace_id),
                Some(container_model_id),
                Some(contained_asset_model_namespace_id),
                Some(contained_asset_model_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    container_compatibility_rules::container_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    container_compatibility_rules::container_model_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    container_compatibility_rules::contained_asset_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    container_compatibility_rules::contained_asset_model_id,
                >>::may_get_column_ref(self),
            ) && ((*container_model_namespace_id == *contained_asset_model_namespace_id)
                && (*container_model_id == *contained_asset_model_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::container_compatibility_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::container_compatibility_rules::container_model_namespace_id::NAME,
                            crate::container_compatibility_rules::contained_asset_model_namespace_id::NAME,
                            crate::container_compatibility_rules::container_model_id::NAME,
                            crate::container_compatibility_rules::contained_asset_model_id::NAME,
                        ],
                        "(container_model_namespace_id, container_model_id) <> (contained_asset_model_namespace_id, contained_asset_model_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for ContainerCompatibilityRule
    {
        fn get_column_ref(
            &self,
        ) -> &<container_compatibility_rules::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for ContainerCompatibilityRule {
        fn get_column_ref(
            &self,
        ) -> &<container_compatibility_rules::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ContainerCompatibilityRule {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerCompatibilityRuleKey {
            ContainerCompatibilityRuleKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `container_models` row that foreign key
        /// `container_compatibility_rules (container_model_namespace_id,
        /// container_model_id) REFERENCES container_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn container_model_key(&self) -> ::aps_resources::ContainerModelKey {
            ::aps_resources::ContainerModelKey {
                namespace_id: self.container_model_namespace_id,
                id: self.container_model_id,
            }
        }
        /// Returns the key of the `physical_asset_models` row that foreign key
        /// `container_compatibility_rules (contained_asset_model_namespace_id,
        /// contained_asset_model_id) REFERENCES physical_asset_models
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn contained_asset_model_key(&self) -> ::aps_resources::PhysicalAssetModelKey {
            ::aps_resources::PhysicalAssetModelKey {
                namespace_id: self.contained_asset_model_namespace_id,
                id: self.contained_asset_model_id,
            }
        }
    }
    /// The primary key of a row of `container_compatibility_rules`.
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
    pub struct ContainerCompatibilityRuleKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_compatibility_rules` row from one
    /// key on its builder.
    pub trait SetContainerCompatibilityRuleKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerCompatibilityRuleKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerCompatibilityRuleKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerCompatibilityRuleKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_compatibility_rules::table>
            + ::diesel_builders::SetColumn<container_compatibility_rules::namespace_id>
            + ::diesel_builders::SetColumn<container_compatibility_rules::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerCompatibilityRuleKey) -> &mut Self {
            ::diesel_builders::SetColumn::<container_compatibility_rules::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<container_compatibility_rules::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `container_compatibility_rules` row
    /// from one key on its builder.
    pub trait TrySetContainerCompatibilityRuleKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerCompatibilityRuleKey,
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
            key: ContainerCompatibilityRuleKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerCompatibilityRuleKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_compatibility_rules::table>
            + ::diesel_builders::TrySetColumn<container_compatibility_rules::namespace_id>
            + ::diesel_builders::TrySetColumn<container_compatibility_rules::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_compatibility_rules::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<container_compatibility_rules::id>>::Error,
        >,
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
            key: ContainerCompatibilityRuleKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_compatibility_rules::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<container_compatibility_rules::id>::try_set_column(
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
    impl From<ContainerCompatibilityRuleKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ContainerCompatibilityRuleKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerCompatibilityRuleKey>
        for (container_compatibility_rules::namespace_id, container_compatibility_rules::id)
    {
        type Output = <(
            container_compatibility_rules::namespace_id,
            container_compatibility_rules::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ContainerCompatibilityRuleKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `container_model_namespace_id, container_model_id` columns of a
    /// `container_compatibility_rules` row from one key on its builder.
    pub trait SetContainerCompatibilityRuleContainerModelKey: Sized {
        /// Sets `container_model_namespace_id`, `container_model_id` from
        /// `key`.
        fn container_model_key_ref(&mut self, key: ::aps_resources::ContainerModelKey)
        -> &mut Self;
        /// Sets `container_model_namespace_id`, `container_model_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn container_model_key(mut self, key: ::aps_resources::ContainerModelKey) -> Self {
            self.container_model_key_ref(key);
            self
        }
    }
    impl<T> SetContainerCompatibilityRuleContainerModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                container_compatibility_rules::container_model_namespace_id,
            > + ::diesel_builders::SetColumn<container_compatibility_rules::container_model_id>,
    {
        #[inline]
        fn container_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_compatibility_rules::container_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                container_compatibility_rules::container_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `container_model_namespace_id, container_model_id`
    /// columns of a `container_compatibility_rules` row from one key on its
    /// builder.
    pub trait TrySetContainerCompatibilityRuleContainerModelKey: Sized {
        /// Checks and sets `container_model_namespace_id`, `container_model_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_container_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `container_model_namespace_id`, `container_model_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_container_model_key(
            mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_container_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerCompatibilityRuleContainerModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                container_compatibility_rules::container_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<container_compatibility_rules::container_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_compatibility_rules::container_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_compatibility_rules::container_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_container_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_compatibility_rules::container_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_compatibility_rules::container_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `contained_asset_model_namespace_id, contained_asset_model_id`
    /// columns of a `container_compatibility_rules` row from one key on its
    /// builder.
    pub trait SetContainerCompatibilityRuleContainedAssetModelKey: Sized {
        /// Sets `contained_asset_model_namespace_id`,
        /// `contained_asset_model_id` from `key`.
        fn contained_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> &mut Self;
        /// Sets `contained_asset_model_namespace_id`,
        /// `contained_asset_model_id` from `key`.
        #[inline]
        #[must_use]
        fn contained_asset_model_key(
            mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Self {
            self.contained_asset_model_key_ref(key);
            self
        }
    }
    impl<T> SetContainerCompatibilityRuleContainedAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                container_compatibility_rules::contained_asset_model_namespace_id,
            > + ::diesel_builders::SetColumn<container_compatibility_rules::contained_asset_model_id>,
    {
        #[inline]
        fn contained_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_compatibility_rules::contained_asset_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                container_compatibility_rules::contained_asset_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `contained_asset_model_namespace_id,
    /// contained_asset_model_id` columns of a `container_compatibility_rules`
    /// row from one key on its builder.
    pub trait TrySetContainerCompatibilityRuleContainedAssetModelKey: Sized {
        /// Checks and sets `contained_asset_model_namespace_id`,
        /// `contained_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_contained_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `contained_asset_model_namespace_id`,
        /// `contained_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_contained_asset_model_key(
            mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_contained_asset_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerCompatibilityRuleContainedAssetModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                container_compatibility_rules::contained_asset_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<container_compatibility_rules::contained_asset_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_compatibility_rules::contained_asset_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_compatibility_rules::contained_asset_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_contained_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_compatibility_rules::contained_asset_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_compatibility_rules::contained_asset_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_compatibility_rules,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_compatibility_rules,
        ::aps_resources::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_compatibility_rules,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_compatibility_rules,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_compatibility_rules,
        ::aps_resources::table_names
    );
}
pub use container_compatibility_rules_model::*;
pub mod container_models_model {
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
    /// Catalog of reusable container models for physical container assets.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = container_models)]
    pub struct ContainerModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from `physical_asset_models`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::physical_asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::physical_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        container_models::namespace_id,
        container_models::id,
        container_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for ContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for ContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for ContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id> for ContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for ContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for ContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ContainerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerModelKey {
            ContainerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `container_models`.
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
    pub struct ContainerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_models` row from one key on its
    /// builder.
    pub trait SetContainerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_models::table>
            + ::diesel_builders::SetColumn<container_models::namespace_id>
            + ::diesel_builders::SetColumn<container_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<container_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<container_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `container_models` row from one key
    /// on its builder.
    pub trait TrySetContainerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerModelKey,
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
            key: ContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_models::table>
            + ::diesel_builders::TrySetColumn<container_models::namespace_id>
            + ::diesel_builders::TrySetColumn<container_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<container_models::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<container_models::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::asset_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::asset_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
                >>::Error,
            >,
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
            key: ContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<container_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<container_models::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ContainerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: ContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: ContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerModelKey>
        for (container_models::namespace_id, container_models::id)
    {
        type Output = <(
            container_models::namespace_id,
            container_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ContainerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `container_models` the procedure runner renders.
    pub const CONTAINER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "container_models",
            asset_table_name: "containers",
            model_column: "container_model_id",
            required: &[
                procedure_like::shape::ColumnShape {
                    name: "organization_namespace_id",
                    label: Some("Namespace of `organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: Some("Organization containing this resource."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "container_model_namespace_id",
                    label: Some("Namespace of `container_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "container_model_id",
                    label: Some("Container model instantiated by this physical container."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(container_models, ::aps_resources::resources);
}
pub use container_models_model::*;
pub mod container_sealer_models_model {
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
    /// Catalog of models whose primary role is sealing container openings.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = container_sealer_models)]
    pub struct ContainerSealerModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from `physical_asset_models`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::physical_asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::physical_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        container_sealer_models::namespace_id,
        container_sealer_models::id,
        container_sealer_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for ContainerSealerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for ContainerSealerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_sealer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for ContainerSealerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for ContainerSealerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for ContainerSealerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_sealer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for ContainerSealerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_sealer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ContainerSealerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerSealerModelKey {
            ContainerSealerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `container_sealer_models`.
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
    pub struct ContainerSealerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_sealer_models` row from one key on
    /// its builder.
    pub trait SetContainerSealerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerSealerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerSealerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerSealerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealer_models::table>
            + ::diesel_builders::SetColumn<container_sealer_models::namespace_id>
            + ::diesel_builders::SetColumn<container_sealer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerSealerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<container_sealer_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<container_sealer_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `container_sealer_models` row from
    /// one key on its builder.
    pub trait TrySetContainerSealerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerSealerModelKey,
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
            key: ContainerSealerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerSealerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealer_models::table>
            + ::diesel_builders::TrySetColumn<container_sealer_models::namespace_id>
            + ::diesel_builders::TrySetColumn<container_sealer_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<container_sealer_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<container_sealer_models::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::asset_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::asset_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
                >>::Error,
            >,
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
            key: ContainerSealerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_sealer_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<container_sealer_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ContainerSealerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: ContainerSealerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerSealerModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: ContainerSealerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerSealerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ContainerSealerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerSealerModelKey>
        for (container_sealer_models::namespace_id, container_sealer_models::id)
    {
        type Output = <(
            container_sealer_models::namespace_id,
            container_sealer_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ContainerSealerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `container_sealer_models` the procedure runner renders.
    pub const CONTAINER_SEALER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "container_sealer_models",
            asset_table_name: "physical_assets",
            model_column: "physical_asset_model_id",
            required: &[
                procedure_like::shape::ColumnShape {
                    name: "organization_namespace_id",
                    label: Some("Namespace of `organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: Some("connetto organization owning the row."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_namespace_id",
                    label: Some("Namespace of `physical_asset_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_id",
                    label: Some("Model of the asset, which must be a physical asset model."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealer_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealer_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealer_models,
        ::aps_resources::resources
    );
}
pub use container_sealer_models_model::*;
pub mod container_sealing_procedure_templates_model {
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
    /// Typed slots and parameters for container sealing.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedure_templates))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (sealable_container_model_namespace_id, sealable_container_model_id),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (sealed_with_model_namespace_id, sealed_with_model_id),
            (
                ::aps_resources::container_sealer_models::namespace_id,
                ::aps_resources::container_sealer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealable_container_slot_namespace_id,
                sealable_container_slot_id,
                namespace_id,
                id,
                sealable_container_model_namespace_id,
                sealable_container_model_id,
                sealable_container_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealed_with_slot_namespace_id,
                sealed_with_slot_id,
                namespace_id,
                id,
                sealed_with_model_namespace_id,
                sealed_with_model_id,
                sealed_with_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealable_container_model_namespace_id,
                sealable_container_model_id,
                sealable_container_model_archived
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sealed_with_model_namespace_id,
                sealed_with_model_id,
                sealed_with_model_archived
            ),
            (
                ::aps_resources::container_sealer_models::namespace_id,
                ::aps_resources::container_sealer_models::id,
                ::aps_resources::container_sealer_models::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = container_sealing_procedure_templates)]
    pub struct ContainerSealingProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sealable_container_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `sealable_container` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sealable_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `sealable_container` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealable_container_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `sealable_container` slot.
        #[table_model(generated)]
        sealable_container_slot_role_id: String,
        /// Namespace of `sealed_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `sealed_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sealed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `sealed_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sealed_with_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `sealed_with` slot.
        #[table_model(generated)]
        sealed_with_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `sealable_container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sealable_container_model_archived: bool,
        /// Archive state of the row named by `sealed_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sealed_with_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        container_sealing_procedure_templates::namespace_id,
        container_sealing_procedure_templates::id,
        container_sealing_procedure_templates::archived
    );
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::namespace_id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for ContainerSealingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.id
        }
    }
    impl ContainerSealingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerSealingProcedureTemplateKey {
            ContainerSealingProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `volumetric_container_models` row that
        /// foreign key `container_sealing_procedure_templates
        /// (sealable_container_model_namespace_id, sealable_container_model_id)
        /// REFERENCES volumetric_container_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn sealable_container_model_key(&self) -> ::aps_resources::VolumetricContainerModelKey {
            ::aps_resources::VolumetricContainerModelKey {
                namespace_id: self.sealable_container_model_namespace_id,
                id: self.sealable_container_model_id,
            }
        }
        /// Returns the key of the `container_sealer_models` row that foreign
        /// key `container_sealing_procedure_templates
        /// (sealed_with_model_namespace_id, sealed_with_model_id) REFERENCES
        /// container_sealer_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn sealed_with_model_key(&self) -> ::aps_resources::ContainerSealerModelKey {
            ::aps_resources::ContainerSealerModelKey {
                namespace_id: self.sealed_with_model_namespace_id,
                id: self.sealed_with_model_id,
            }
        }
    }
    /// The primary key of a row of `container_sealing_procedure_templates`.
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
    pub struct ContainerSealingProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_sealing_procedure_templates` row
    /// from one key on its builder.
    pub trait SetContainerSealingProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerSealingProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerSealingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerSealingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealing_procedure_templates::table>
            + ::diesel_builders::SetColumn<container_sealing_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<container_sealing_procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerSealingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_sealing_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<container_sealing_procedure_templates::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::procedure_templates::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a
    /// `container_sealing_procedure_templates` row from one key on its builder.
    pub trait TrySetContainerSealingProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerSealingProcedureTemplateKey,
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
            key: ContainerSealingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerSealingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealing_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<container_sealing_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<container_sealing_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_sealing_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_sealing_procedure_templates::id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedure_templates::id,
                >>::Error,
            >,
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
            key: ContainerSealingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ContainerSealingProcedureTemplateKey> for ::aps_resources::ProcedureTemplateKey {
        #[inline]
        fn from(key: ContainerSealingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerSealingProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ContainerSealingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerSealingProcedureTemplateKey>
        for (
            container_sealing_procedure_templates::namespace_id,
            container_sealing_procedure_templates::id,
        )
    {
        type Output =
            <(
                container_sealing_procedure_templates::namespace_id,
                container_sealing_procedure_templates::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ContainerSealingProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `sealable_container_model_namespace_id,
    /// sealable_container_model_id` columns of a
    /// `container_sealing_procedure_templates` row from one key on its builder.
    pub trait SetContainerSealingProcedureTemplateSealableContainerModelKey: Sized {
        /// Sets `sealable_container_model_namespace_id`,
        /// `sealable_container_model_id` from `key`.
        fn sealable_container_model_key_ref(
            &mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> &mut Self;
        /// Sets `sealable_container_model_namespace_id`,
        /// `sealable_container_model_id` from `key`.
        #[inline]
        #[must_use]
        fn sealable_container_model_key(
            mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> Self {
            self.sealable_container_model_key_ref(key);
            self
        }
    }
    impl<T> SetContainerSealingProcedureTemplateSealableContainerModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                container_sealing_procedure_templates::sealable_container_model_namespace_id,
            > + ::diesel_builders::SetColumn<
                container_sealing_procedure_templates::sealable_container_model_id,
            >,
    {
        #[inline]
        fn sealable_container_model_key_ref(
            &mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_sealing_procedure_templates::sealable_container_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                container_sealing_procedure_templates::sealable_container_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `sealable_container_model_namespace_id,
    /// sealable_container_model_id` columns of a
    /// `container_sealing_procedure_templates` row from one key on its builder.
    pub trait TrySetContainerSealingProcedureTemplateSealableContainerModelKey: Sized {
        /// Checks and sets `sealable_container_model_namespace_id`,
        /// `sealable_container_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_sealable_container_model_key_ref(
            &mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `sealable_container_model_namespace_id`,
        /// `sealable_container_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_sealable_container_model_key(
            mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_sealable_container_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerSealingProcedureTemplateSealableContainerModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                container_sealing_procedure_templates::sealable_container_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                container_sealing_procedure_templates::sealable_container_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_sealing_procedure_templates::sealable_container_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_sealing_procedure_templates::sealable_container_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_sealable_container_model_key_ref(
            &mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedure_templates::sealable_container_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedure_templates::sealable_container_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `sealed_with_model_namespace_id, sealed_with_model_id` columns
    /// of a `container_sealing_procedure_templates` row from one key on its
    /// builder.
    pub trait SetContainerSealingProcedureTemplateSealedWithModelKey: Sized {
        /// Sets `sealed_with_model_namespace_id`, `sealed_with_model_id` from
        /// `key`.
        fn sealed_with_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerSealerModelKey,
        ) -> &mut Self;
        /// Sets `sealed_with_model_namespace_id`, `sealed_with_model_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn sealed_with_model_key(mut self, key: ::aps_resources::ContainerSealerModelKey) -> Self {
            self.sealed_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetContainerSealingProcedureTemplateSealedWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                container_sealing_procedure_templates::sealed_with_model_namespace_id,
            > + ::diesel_builders::SetColumn<
                container_sealing_procedure_templates::sealed_with_model_id,
            >,
    {
        #[inline]
        fn sealed_with_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerSealerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_sealing_procedure_templates::sealed_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                container_sealing_procedure_templates::sealed_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `sealed_with_model_namespace_id,
    /// sealed_with_model_id` columns of a
    /// `container_sealing_procedure_templates` row from one key on its builder.
    pub trait TrySetContainerSealingProcedureTemplateSealedWithModelKey: Sized {
        /// Checks and sets `sealed_with_model_namespace_id`,
        /// `sealed_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_sealed_with_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerSealerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `sealed_with_model_namespace_id`,
        /// `sealed_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_sealed_with_model_key(
            mut self,
            key: ::aps_resources::ContainerSealerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_sealed_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerSealingProcedureTemplateSealedWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                container_sealing_procedure_templates::sealed_with_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                container_sealing_procedure_templates::sealed_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_sealing_procedure_templates::sealed_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_sealing_procedure_templates::sealed_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_sealed_with_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerSealerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedure_templates::sealed_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedure_templates::sealed_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Shape of `container_sealing_procedure_templates` the procedure runner
    /// renders.
    pub const CONTAINER_SEALING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "container_sealing_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "sealable_container",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "sealable_container_slot_id",
                    model_column: "sealable_container_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "sealed_with",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "container_sealer_models",
                    slot_column: "sealed_with_slot_id",
                    model_column: "sealed_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_resources::container_sealer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_resources::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedure_templates,
        ::aps_resources::volumetric_container_models
    );
}
pub use container_sealing_procedure_templates_model::*;
pub mod container_sealing_procedures_model {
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
    /// Recorded execution of a container sealing template.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::procedures::namespace_id, ::aps_resources::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                container_sealing_procedure_template_namespace_id,
                container_sealing_procedure_template_id
            ),
            (
                ::aps_resources::container_sealing_procedure_templates::namespace_id,
                ::aps_resources::container_sealing_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                container_sealing_procedure_template_namespace_id,
                container_sealing_procedure_template_id,
                container_sealing_procedure_template_archived
            ),
            (
                ::aps_resources::container_sealing_procedure_templates::namespace_id,
                ::aps_resources::container_sealing_procedure_templates::id,
                ::aps_resources::container_sealing_procedure_templates::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = container_sealing_procedures)]
    pub struct ContainerSealingProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_sealing_procedure_template_id`.
        #[same_as(aps_resources::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_sealing_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_resources::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_sealing_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_resources::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `container_sealing_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        container_sealing_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::namespace_id>
        for ContainerSealingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::id> for ContainerSealingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for ContainerSealingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for ContainerSealingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<container_sealing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ContainerSealingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerSealingProcedureKey {
            ContainerSealingProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `container_sealing_procedure_templates` row
        /// that foreign key `container_sealing_procedures
        /// (container_sealing_procedure_template_namespace_id,
        /// container_sealing_procedure_template_id) REFERENCES
        /// container_sealing_procedure_templates (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn container_sealing_procedure_template_key(
            &self,
        ) -> ::aps_resources::ContainerSealingProcedureTemplateKey {
            ::aps_resources::ContainerSealingProcedureTemplateKey {
                namespace_id: self.container_sealing_procedure_template_namespace_id,
                id: self.container_sealing_procedure_template_id,
            }
        }
    }
    /// The primary key of a row of `container_sealing_procedures`.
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
    pub struct ContainerSealingProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_sealing_procedures` row from one
    /// key on its builder.
    pub trait SetContainerSealingProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerSealingProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerSealingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerSealingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealing_procedures::table>
            + ::diesel_builders::SetColumn<container_sealing_procedures::namespace_id>
            + ::diesel_builders::SetColumn<container_sealing_procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerSealingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<container_sealing_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<container_sealing_procedures::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::procedures::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `container_sealing_procedures` row
    /// from one key on its builder.
    pub trait TrySetContainerSealingProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerSealingProcedureKey,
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
            key: ContainerSealingProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerSealingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_sealing_procedures::table>
            + ::diesel_builders::TrySetColumn<container_sealing_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<container_sealing_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_sealing_procedures::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<container_sealing_procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedures::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::procedures::id>>::Error>,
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
            key: ContainerSealingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<container_sealing_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::procedures::id>::try_set_column(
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
    impl From<ContainerSealingProcedureKey> for ::aps_resources::ProcedureKey {
        #[inline]
        fn from(key: ContainerSealingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerSealingProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ContainerSealingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerSealingProcedureKey>
        for (container_sealing_procedures::namespace_id, container_sealing_procedures::id)
    {
        type Output = <(
            container_sealing_procedures::namespace_id,
            container_sealing_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ContainerSealingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `container_sealing_procedure_template_namespace_id,
    /// container_sealing_procedure_template_id` columns of a
    /// `container_sealing_procedures` row from one key on its builder.
    pub trait SetContainerSealingProcedureContainerSealingProcedureTemplateKey: Sized {
        /// Sets `container_sealing_procedure_template_namespace_id`,
        /// `container_sealing_procedure_template_id` from `key`.
        fn container_sealing_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::ContainerSealingProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `container_sealing_procedure_template_namespace_id`,
        /// `container_sealing_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn container_sealing_procedure_template_key(
            mut self,
            key: ::aps_resources::ContainerSealingProcedureTemplateKey,
        ) -> Self {
            self.container_sealing_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetContainerSealingProcedureContainerSealingProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                container_sealing_procedures::container_sealing_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                container_sealing_procedures::container_sealing_procedure_template_id,
            >,
    {
        #[inline]
        fn container_sealing_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::ContainerSealingProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_sealing_procedures::container_sealing_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                container_sealing_procedures::container_sealing_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `container_sealing_procedure_template_namespace_id,
    /// container_sealing_procedure_template_id` columns of a
    /// `container_sealing_procedures` row from one key on its builder.
    pub trait TrySetContainerSealingProcedureContainerSealingProcedureTemplateKey: Sized {
        /// Checks and sets `container_sealing_procedure_template_namespace_id`,
        /// `container_sealing_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_container_sealing_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::ContainerSealingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `container_sealing_procedure_template_namespace_id`,
        /// `container_sealing_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_container_sealing_procedure_template_key(
            mut self,
            key: ::aps_resources::ContainerSealingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_container_sealing_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerSealingProcedureContainerSealingProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                container_sealing_procedures::container_sealing_procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                container_sealing_procedures::container_sealing_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_sealing_procedures::container_sealing_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_sealing_procedures::container_sealing_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_container_sealing_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::ContainerSealingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedures::container_sealing_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_sealing_procedures::container_sealing_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for container_sealing_procedures::table {
        type ProcedureTemplateTable = aps_resources::container_sealing_procedure_templates::table;
    }
    /// Shape of `container_sealing_procedures` the procedure runner renders.
    pub const CONTAINER_SEALING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "container_sealing_procedures",
            template_table_name: "container_sealing_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedures,
        ::aps_resources::container_sealing_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedures,
        ::aps_resources::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_sealing_procedures,
        ::aps_resources::resources
    );
}
pub use container_sealing_procedures_model::*;
pub mod digital_asset_models_model {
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
    #[table_model(ancestors(aps_resources::resources, aps_resources::asset_models))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = digital_asset_models)]
    pub struct DigitalAssetModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the asset model this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row.
        #[same_as(aps_resources::asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Media type of the files this model describes.
        mime_type: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        digital_asset_models::namespace_id,
        digital_asset_models::id,
        digital_asset_models::mime_type,
        digital_asset_models::organization_namespace_id,
        digital_asset_models::organization_id
    );
    impl ::diesel_builders::ValidateColumn<digital_asset_models::mime_type>
        for <digital_asset_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(mime_type: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if mime_type.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::digital_asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::digital_asset_models::mime_type::NAME,
                ));
            }
            if mime_type.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::digital_asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::digital_asset_models::mime_type::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for DigitalAssetModel {
        fn get_column_ref(
            &self,
        ) -> &<digital_asset_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for DigitalAssetModel {
        fn get_column_ref(
            &self,
        ) -> &<digital_asset_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for DigitalAssetModel {
        fn get_column_ref(
            &self,
        ) -> &<digital_asset_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for DigitalAssetModel {
        fn get_column_ref(
            &self,
        ) -> &<digital_asset_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl DigitalAssetModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DigitalAssetModelKey {
            DigitalAssetModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `digital_asset_models`.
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
    pub struct DigitalAssetModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `digital_asset_models` row from one key on its
    /// builder.
    pub trait SetDigitalAssetModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DigitalAssetModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DigitalAssetModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDigitalAssetModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = digital_asset_models::table>
            + ::diesel_builders::SetColumn<digital_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<digital_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DigitalAssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<digital_asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<digital_asset_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `digital_asset_models` row from one
    /// key on its builder.
    pub trait TrySetDigitalAssetModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: DigitalAssetModelKey,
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
            key: DigitalAssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDigitalAssetModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = digital_asset_models::table>
            + ::diesel_builders::TrySetColumn<digital_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<digital_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<digital_asset_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<digital_asset_models::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::asset_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::asset_models::id>>::Error,
        >,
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
            key: DigitalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<digital_asset_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<digital_asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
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
    impl From<DigitalAssetModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: DigitalAssetModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<DigitalAssetModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: DigitalAssetModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<DigitalAssetModelKey>
        for (digital_asset_models::namespace_id, digital_asset_models::id)
    {
        type Output = <(
            digital_asset_models::namespace_id,
            digital_asset_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: DigitalAssetModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `digital_asset_models` the procedure runner renders.
    pub const DIGITAL_ASSET_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "digital_asset_models",
            asset_table_name: "digital_assets",
            model_column: "digital_asset_model_id",
            required: &[
                procedure_like::shape::ColumnShape {
                    name: "organization_namespace_id",
                    label: Some("Namespace of `organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: Some("connetto organization owning the row."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "digital_asset_model_namespace_id",
                    label: Some("Namespace of `digital_asset_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "digital_asset_model_id",
                    label: Some("Model of the asset, which must be a digital asset model."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        digital_asset_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        digital_asset_models,
        ::aps_resources::resources
    );
}
pub use digital_asset_models_model::*;
pub mod disposal_procedure_templates_model {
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
    /// Typed slots and parameters for disposal.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedure_templates))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (disposed_asset_model_namespace_id, disposed_asset_model_id),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                disposed_asset_slot_namespace_id,
                disposed_asset_slot_id,
                namespace_id,
                id,
                disposed_asset_model_namespace_id,
                disposed_asset_model_id,
                disposed_asset_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                disposed_asset_model_namespace_id,
                disposed_asset_model_id,
                disposed_asset_model_archived
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = disposal_procedure_templates)]
    pub struct DisposalProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposed_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `disposed_asset` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposed_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `disposed_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposed_asset_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `disposed_asset` slot.
        #[table_model(generated)]
        disposed_asset_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `disposed_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        disposed_asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        disposal_procedure_templates::namespace_id,
        disposal_procedure_templates::id,
        disposal_procedure_templates::archived
    );
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::namespace_id>
        for DisposalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::id>
        for DisposalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for DisposalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for DisposalProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl DisposalProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DisposalProcedureTemplateKey {
            DisposalProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `physical_asset_models` row that foreign key
        /// `disposal_procedure_templates (disposed_asset_model_namespace_id,
        /// disposed_asset_model_id) REFERENCES physical_asset_models
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn disposed_asset_model_key(&self) -> ::aps_resources::PhysicalAssetModelKey {
            ::aps_resources::PhysicalAssetModelKey {
                namespace_id: self.disposed_asset_model_namespace_id,
                id: self.disposed_asset_model_id,
            }
        }
    }
    /// The primary key of a row of `disposal_procedure_templates`.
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
    pub struct DisposalProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `disposal_procedure_templates` row from one
    /// key on its builder.
    pub trait SetDisposalProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DisposalProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DisposalProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDisposalProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = disposal_procedure_templates::table>
            + ::diesel_builders::SetColumn<disposal_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<disposal_procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DisposalProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<disposal_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<disposal_procedure_templates::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::procedure_templates::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `disposal_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetDisposalProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: DisposalProcedureTemplateKey,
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
            key: DisposalProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDisposalProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = disposal_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<disposal_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<disposal_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    disposal_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<disposal_procedure_templates::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedure_templates::id,
                >>::Error,
            >,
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
            key: DisposalProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                disposal_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<disposal_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<DisposalProcedureTemplateKey> for ::aps_resources::ProcedureTemplateKey {
        #[inline]
        fn from(key: DisposalProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<DisposalProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: DisposalProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<DisposalProcedureTemplateKey>
        for (disposal_procedure_templates::namespace_id, disposal_procedure_templates::id)
    {
        type Output = <(
            disposal_procedure_templates::namespace_id,
            disposal_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: DisposalProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `disposed_asset_model_namespace_id, disposed_asset_model_id`
    /// columns of a `disposal_procedure_templates` row from one key on its
    /// builder.
    pub trait SetDisposalProcedureTemplateDisposedAssetModelKey: Sized {
        /// Sets `disposed_asset_model_namespace_id`, `disposed_asset_model_id`
        /// from `key`.
        fn disposed_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> &mut Self;
        /// Sets `disposed_asset_model_namespace_id`, `disposed_asset_model_id`
        /// from `key`.
        #[inline]
        #[must_use]
        fn disposed_asset_model_key(mut self, key: ::aps_resources::PhysicalAssetModelKey) -> Self {
            self.disposed_asset_model_key_ref(key);
            self
        }
    }
    impl<T> SetDisposalProcedureTemplateDisposedAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                disposal_procedure_templates::disposed_asset_model_namespace_id,
            > + ::diesel_builders::SetColumn<disposal_procedure_templates::disposed_asset_model_id>,
    {
        #[inline]
        fn disposed_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                disposal_procedure_templates::disposed_asset_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                disposal_procedure_templates::disposed_asset_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `disposed_asset_model_namespace_id,
    /// disposed_asset_model_id` columns of a `disposal_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetDisposalProcedureTemplateDisposedAssetModelKey: Sized {
        /// Checks and sets `disposed_asset_model_namespace_id`,
        /// `disposed_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_disposed_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `disposed_asset_model_namespace_id`,
        /// `disposed_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_disposed_asset_model_key(
            mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_disposed_asset_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDisposalProcedureTemplateDisposedAssetModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                disposal_procedure_templates::disposed_asset_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<disposal_procedure_templates::disposed_asset_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                disposal_procedure_templates::disposed_asset_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                disposal_procedure_templates::disposed_asset_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_disposed_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                disposal_procedure_templates::disposed_asset_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                disposal_procedure_templates::disposed_asset_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Shape of `disposal_procedure_templates` the procedure runner renders.
    pub const DISPOSAL_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "disposal_procedure_templates",
            setpoints: &[],
            slots: &[procedure_like::shape::SlotShape {
                name: "disposed_asset",
                role: procedure_like::shape::SlotRole::Consumed,
                model_table_name: "physical_asset_models",
                slot_column: "disposed_asset_slot_id",
                model_column: "disposed_asset_model_id",
                placed_into: None,
                retrieved_from: None,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedure_templates,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedure_templates,
        ::aps_resources::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedure_templates,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedure_templates,
        ::aps_resources::resources
    );
}
pub use disposal_procedure_templates_model::*;
pub mod disposal_procedures_model {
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
    /// Recorded execution of a disposal template.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::procedures::namespace_id, ::aps_resources::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (disposal_procedure_template_namespace_id, disposal_procedure_template_id),
            (
                ::aps_resources::disposal_procedure_templates::namespace_id,
                ::aps_resources::disposal_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                disposal_procedure_template_namespace_id,
                disposal_procedure_template_id,
                disposal_procedure_template_archived
            ),
            (
                ::aps_resources::disposal_procedure_templates::namespace_id,
                ::aps_resources::disposal_procedure_templates::id,
                ::aps_resources::disposal_procedure_templates::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = disposal_procedures)]
    pub struct DisposalProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `disposal_procedure_template_id`.
        #[same_as(aps_resources::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposal_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_resources::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        disposal_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_resources::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `disposal_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        disposal_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::namespace_id> for DisposalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::id> for DisposalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for DisposalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for DisposalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<disposal_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl DisposalProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DisposalProcedureKey {
            DisposalProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `disposal_procedure_templates` row that
        /// foreign key `disposal_procedures
        /// (disposal_procedure_template_namespace_id,
        /// disposal_procedure_template_id) REFERENCES
        /// disposal_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn disposal_procedure_template_key(
            &self,
        ) -> ::aps_resources::DisposalProcedureTemplateKey {
            ::aps_resources::DisposalProcedureTemplateKey {
                namespace_id: self.disposal_procedure_template_namespace_id,
                id: self.disposal_procedure_template_id,
            }
        }
    }
    /// The primary key of a row of `disposal_procedures`.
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
    pub struct DisposalProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `disposal_procedures` row from one key on its
    /// builder.
    pub trait SetDisposalProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DisposalProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DisposalProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDisposalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = disposal_procedures::table>
            + ::diesel_builders::SetColumn<disposal_procedures::namespace_id>
            + ::diesel_builders::SetColumn<disposal_procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DisposalProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<disposal_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<disposal_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::procedures::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `disposal_procedures` row from one
    /// key on its builder.
    pub trait TrySetDisposalProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: DisposalProcedureKey,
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
            key: DisposalProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDisposalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = disposal_procedures::table>
            + ::diesel_builders::TrySetColumn<disposal_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<disposal_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<disposal_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<disposal_procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedures::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::procedures::id>>::Error>,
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
            key: DisposalProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<disposal_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<disposal_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::procedures::id>::try_set_column(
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
    impl From<DisposalProcedureKey> for ::aps_resources::ProcedureKey {
        #[inline]
        fn from(key: DisposalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<DisposalProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: DisposalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<DisposalProcedureKey>
        for (disposal_procedures::namespace_id, disposal_procedures::id)
    {
        type Output = <(
            disposal_procedures::namespace_id,
            disposal_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: DisposalProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `disposal_procedure_template_namespace_id,
    /// disposal_procedure_template_id` columns of a `disposal_procedures` row
    /// from one key on its builder.
    pub trait SetDisposalProcedureDisposalProcedureTemplateKey: Sized {
        /// Sets `disposal_procedure_template_namespace_id`,
        /// `disposal_procedure_template_id` from `key`.
        fn disposal_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::DisposalProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `disposal_procedure_template_namespace_id`,
        /// `disposal_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn disposal_procedure_template_key(
            mut self,
            key: ::aps_resources::DisposalProcedureTemplateKey,
        ) -> Self {
            self.disposal_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetDisposalProcedureDisposalProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                disposal_procedures::disposal_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<disposal_procedures::disposal_procedure_template_id>,
    {
        #[inline]
        fn disposal_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::DisposalProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                disposal_procedures::disposal_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                disposal_procedures::disposal_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `disposal_procedure_template_namespace_id,
    /// disposal_procedure_template_id` columns of a `disposal_procedures` row
    /// from one key on its builder.
    pub trait TrySetDisposalProcedureDisposalProcedureTemplateKey: Sized {
        /// Checks and sets `disposal_procedure_template_namespace_id`,
        /// `disposal_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_disposal_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::DisposalProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `disposal_procedure_template_namespace_id`,
        /// `disposal_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_disposal_procedure_template_key(
            mut self,
            key: ::aps_resources::DisposalProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_disposal_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDisposalProcedureDisposalProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                disposal_procedures::disposal_procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<disposal_procedures::disposal_procedure_template_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                disposal_procedures::disposal_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                disposal_procedures::disposal_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_disposal_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::DisposalProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                disposal_procedures::disposal_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                disposal_procedures::disposal_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for disposal_procedures::table {
        type ProcedureTemplateTable = aps_resources::disposal_procedure_templates::table;
    }
    /// Shape of `disposal_procedures` the procedure runner renders.
    pub const DISPOSAL_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "disposal_procedures",
            template_table_name: "disposal_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedures,
        ::aps_resources::disposal_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedures,
        ::aps_resources::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        disposal_procedures,
        ::aps_resources::resources
    );
}
pub use disposal_procedures_model::*;
pub mod freezer_models_model {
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
    /// Catalog of freezer model definitions.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = freezer_models)]
    pub struct FreezerModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from physical_asset_models.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::physical_asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::physical_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        freezer_models::namespace_id,
        freezer_models::id,
        freezer_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for FreezerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id> for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for FreezerModel {
        fn get_column_ref(
            &self,
        ) -> &<freezer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl FreezerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FreezerModelKey {
            FreezerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `freezer_models`.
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
    pub struct FreezerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `freezer_models` row from one key on its
    /// builder.
    pub trait SetFreezerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FreezerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFreezerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezer_models::table>
            + ::diesel_builders::SetColumn<freezer_models::namespace_id>
            + ::diesel_builders::SetColumn<freezer_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FreezerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<freezer_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<freezer_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `freezer_models` row from one key
    /// on its builder.
    pub trait TrySetFreezerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: FreezerModelKey,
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
            key: FreezerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezer_models::table>
            + ::diesel_builders::TrySetColumn<freezer_models::namespace_id>
            + ::diesel_builders::TrySetColumn<freezer_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freezer_models::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freezer_models::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::asset_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::asset_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
                >>::Error,
            >,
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
            key: FreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<freezer_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<freezer_models::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<FreezerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: FreezerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezerModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: FreezerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: FreezerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezerModelKey>
        for (freezer_models::namespace_id, freezer_models::id)
    {
        type Output = <(
            freezer_models::namespace_id,
            freezer_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FreezerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `freezer_models` the procedure runner renders.
    pub const FREEZER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "freezer_models",
            asset_table_name: "physical_assets",
            model_column: "physical_asset_model_id",
            required: &[
                procedure_like::shape::ColumnShape {
                    name: "organization_namespace_id",
                    label: Some("Namespace of `organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: Some("connetto organization owning the row."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_namespace_id",
                    label: Some("Namespace of `physical_asset_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_id",
                    label: Some("Model of the asset, which must be a physical asset model."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(freezer_models, ::aps_resources::asset_models);
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezer_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(freezer_models, ::aps_resources::resources);
}
pub use freezer_models_model::*;
pub mod freezing_procedure_templates_model {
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
    /// Typed slots and parameters for freezing.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedure_templates))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (frozen_with_model_namespace_id, frozen_with_model_id),
            (
                ::aps_resources::freezer_models::namespace_id,
                ::aps_resources::freezer_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (frozen_container_model_namespace_id, frozen_container_model_id),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                frozen_with_slot_namespace_id,
                frozen_with_slot_id,
                namespace_id,
                id,
                frozen_with_model_namespace_id,
                frozen_with_model_id,
                frozen_with_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                frozen_container_slot_namespace_id,
                frozen_container_slot_id,
                namespace_id,
                id,
                frozen_container_model_namespace_id,
                frozen_container_model_id,
                frozen_container_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                frozen_with_model_namespace_id,
                frozen_with_model_id,
                frozen_with_model_archived
            ),
            (
                ::aps_resources::freezer_models::namespace_id,
                ::aps_resources::freezer_models::id,
                ::aps_resources::freezer_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                frozen_container_model_namespace_id,
                frozen_container_model_id,
                frozen_container_model_archived
            ),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id,
                ::aps_resources::volumetric_container_models::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = freezing_procedure_templates)]
    pub struct FreezingProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `frozen_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `frozen_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `frozen_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `frozen_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_with_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `frozen_with` slot.
        #[table_model(generated)]
        frozen_with_slot_role_id: String,
        /// Namespace of `frozen_container_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_container_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `frozen_container` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_container_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `frozen_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_container_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `frozen_container` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        frozen_container_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `frozen_container` slot.
        #[table_model(generated)]
        frozen_container_slot_role_id: String,
        /// Target temperature in kelvin.
        #[table_model(database_default)]
        temperature_k: f64,
        /// Allowed temperature deviation as a percentage of the target.
        #[table_model(database_default)]
        temperature_tolerance_percentage: f64,
        /// Treatment duration in seconds.
        #[table_model(database_default)]
        duration_s: f64,
        /// Allowed duration deviation as a percentage of the target.
        #[table_model(database_default)]
        duration_tolerance_percentage: f64,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `frozen_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        frozen_with_model_archived: bool,
        /// Archive state of the row named by `frozen_container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        frozen_container_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        freezing_procedure_templates::namespace_id,
        freezing_procedure_templates::id,
        freezing_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<freezing_procedure_templates::temperature_k>
        for <freezing_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::temperature_k::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::freezing_procedure_templates::temperature_k::NAME],
                        "temperature_k < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::ValidateColumn<
            freezing_procedure_templates::temperature_tolerance_percentage,
        > for <freezing_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*temperature_tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::temperature_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::temperature_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<freezing_procedure_templates::duration_s>
        for <freezing_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(duration_s: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*duration_s)
                <= ::sql_values::postgres::PgFloat8::from(1800f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::duration_s::NAME,
                        1800f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*duration_s)
                > ::sql_values::postgres::PgFloat8::from(604800f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::duration_s::NAME,
                        604800f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::ValidateColumn<
            freezing_procedure_templates::duration_tolerance_percentage,
        > for <freezing_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(duration_tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*duration_tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::duration_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*duration_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::freezing_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::freezing_procedure_templates::duration_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::namespace_id>
        for FreezingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::id>
        for FreezingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for FreezingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for FreezingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl FreezingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FreezingProcedureTemplateKey {
            FreezingProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `freezer_models` row that foreign key
        /// `freezing_procedure_templates (frozen_with_model_namespace_id,
        /// frozen_with_model_id) REFERENCES freezer_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn frozen_with_model_key(&self) -> ::aps_resources::FreezerModelKey {
            ::aps_resources::FreezerModelKey {
                namespace_id: self.frozen_with_model_namespace_id,
                id: self.frozen_with_model_id,
            }
        }
        /// Returns the key of the `volumetric_container_models` row that
        /// foreign key `freezing_procedure_templates
        /// (frozen_container_model_namespace_id, frozen_container_model_id)
        /// REFERENCES volumetric_container_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn frozen_container_model_key(&self) -> ::aps_resources::VolumetricContainerModelKey {
            ::aps_resources::VolumetricContainerModelKey {
                namespace_id: self.frozen_container_model_namespace_id,
                id: self.frozen_container_model_id,
            }
        }
    }
    /// The primary key of a row of `freezing_procedure_templates`.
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
    pub struct FreezingProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `freezing_procedure_templates` row from one
    /// key on its builder.
    pub trait SetFreezingProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezingProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FreezingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFreezingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezing_procedure_templates::table>
            + ::diesel_builders::SetColumn<freezing_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<freezing_procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FreezingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<freezing_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<freezing_procedure_templates::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::procedure_templates::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `freezing_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetFreezingProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: FreezingProcedureTemplateKey,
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
            key: FreezingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezing_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<freezing_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<freezing_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    freezing_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freezing_procedure_templates::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedure_templates::id,
                >>::Error,
            >,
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
            key: FreezingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freezing_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<freezing_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<FreezingProcedureTemplateKey> for ::aps_resources::ProcedureTemplateKey {
        #[inline]
        fn from(key: FreezingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezingProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: FreezingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezingProcedureTemplateKey>
        for (freezing_procedure_templates::namespace_id, freezing_procedure_templates::id)
    {
        type Output = <(
            freezing_procedure_templates::namespace_id,
            freezing_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FreezingProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `frozen_with_model_namespace_id, frozen_with_model_id` columns
    /// of a `freezing_procedure_templates` row from one key on its builder.
    pub trait SetFreezingProcedureTemplateFrozenWithModelKey: Sized {
        /// Sets `frozen_with_model_namespace_id`, `frozen_with_model_id` from
        /// `key`.
        fn frozen_with_model_key_ref(&mut self, key: ::aps_resources::FreezerModelKey)
        -> &mut Self;
        /// Sets `frozen_with_model_namespace_id`, `frozen_with_model_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn frozen_with_model_key(mut self, key: ::aps_resources::FreezerModelKey) -> Self {
            self.frozen_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetFreezingProcedureTemplateFrozenWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                freezing_procedure_templates::frozen_with_model_namespace_id,
            > + ::diesel_builders::SetColumn<freezing_procedure_templates::frozen_with_model_id>,
    {
        #[inline]
        fn frozen_with_model_key_ref(
            &mut self,
            key: ::aps_resources::FreezerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freezing_procedure_templates::frozen_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                freezing_procedure_templates::frozen_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `frozen_with_model_namespace_id,
    /// frozen_with_model_id` columns of a `freezing_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetFreezingProcedureTemplateFrozenWithModelKey: Sized {
        /// Checks and sets `frozen_with_model_namespace_id`,
        /// `frozen_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_frozen_with_model_key_ref(
            &mut self,
            key: ::aps_resources::FreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `frozen_with_model_namespace_id`,
        /// `frozen_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_frozen_with_model_key(
            mut self,
            key: ::aps_resources::FreezerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_frozen_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezingProcedureTemplateFrozenWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                freezing_procedure_templates::frozen_with_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<freezing_procedure_templates::frozen_with_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedure_templates::frozen_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedure_templates::frozen_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_frozen_with_model_key_ref(
            &mut self,
            key: ::aps_resources::FreezerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freezing_procedure_templates::frozen_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freezing_procedure_templates::frozen_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `frozen_container_model_namespace_id,
    /// frozen_container_model_id` columns of a `freezing_procedure_templates`
    /// row from one key on its builder.
    pub trait SetFreezingProcedureTemplateFrozenContainerModelKey: Sized {
        /// Sets `frozen_container_model_namespace_id`,
        /// `frozen_container_model_id` from `key`.
        fn frozen_container_model_key_ref(
            &mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> &mut Self;
        /// Sets `frozen_container_model_namespace_id`,
        /// `frozen_container_model_id` from `key`.
        #[inline]
        #[must_use]
        fn frozen_container_model_key(
            mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> Self {
            self.frozen_container_model_key_ref(key);
            self
        }
    }
    impl<T> SetFreezingProcedureTemplateFrozenContainerModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                freezing_procedure_templates::frozen_container_model_namespace_id,
            > + ::diesel_builders::SetColumn<freezing_procedure_templates::frozen_container_model_id>,
    {
        #[inline]
        fn frozen_container_model_key_ref(
            &mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freezing_procedure_templates::frozen_container_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                freezing_procedure_templates::frozen_container_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `frozen_container_model_namespace_id,
    /// frozen_container_model_id` columns of a `freezing_procedure_templates`
    /// row from one key on its builder.
    pub trait TrySetFreezingProcedureTemplateFrozenContainerModelKey: Sized {
        /// Checks and sets `frozen_container_model_namespace_id`,
        /// `frozen_container_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_frozen_container_model_key_ref(
            &mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `frozen_container_model_namespace_id`,
        /// `frozen_container_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_frozen_container_model_key(
            mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_frozen_container_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezingProcedureTemplateFrozenContainerModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                freezing_procedure_templates::frozen_container_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<freezing_procedure_templates::frozen_container_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedure_templates::frozen_container_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedure_templates::frozen_container_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_frozen_container_model_key_ref(
            &mut self,
            key: ::aps_resources::VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freezing_procedure_templates::frozen_container_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freezing_procedure_templates::frozen_container_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Shape of `freezing_procedure_templates` the procedure runner renders.
    pub const FREEZING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "freezing_procedure_templates",
            setpoints: &[
                procedure_like::shape::ColumnShape {
                    name: "temperature_k",
                    label: Some("Target temperature in kelvin."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Kelvin),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "temperature_tolerance_percentage",
                    label: Some("Allowed temperature deviation as a percentage of the target."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Percentage),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "duration_s",
                    label: Some("Treatment duration in seconds."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Second),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "duration_tolerance_percentage",
                    label: Some("Allowed duration deviation as a percentage of the target."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Percentage),
                    required: true,
                },
            ],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "frozen_with",
                    role: procedure_like::shape::SlotRole::Instrument,
                    model_table_name: "freezer_models",
                    slot_column: "frozen_with_slot_id",
                    model_column: "frozen_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "frozen_container",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "volumetric_container_models",
                    slot_column: "frozen_container_slot_id",
                    model_column: "frozen_container_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedure_templates,
        ::aps_resources::freezer_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedure_templates,
        ::aps_resources::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedure_templates,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedure_templates,
        ::aps_resources::volumetric_container_models
    );
}
pub use freezing_procedure_templates_model::*;
pub mod freezing_procedures_model {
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
    /// Recorded execution of a freezing template.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::procedures::namespace_id, ::aps_resources::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (freezing_procedure_template_namespace_id, freezing_procedure_template_id),
            (
                ::aps_resources::freezing_procedure_templates::namespace_id,
                ::aps_resources::freezing_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                freezing_procedure_template_namespace_id,
                freezing_procedure_template_id,
                freezing_procedure_template_archived
            ),
            (
                ::aps_resources::freezing_procedure_templates::namespace_id,
                ::aps_resources::freezing_procedure_templates::id,
                ::aps_resources::freezing_procedure_templates::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = freezing_procedures)]
    pub struct FreezingProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `freezing_procedure_template_id`.
        #[same_as(aps_resources::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freezing_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_resources::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        freezing_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_resources::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured temperature k.
        temperature_k: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `freezing_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        freezing_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<freezing_procedures::temperature_k>
        for <freezing_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::freezing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::freezing_procedures::temperature_k::NAME,
                    0f64,
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::freezing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::freezing_procedures::temperature_k::NAME],
                    "temperature_k < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<freezing_procedures::table>
        for <freezing_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(temperature_k)) = (
                <Self as diesel_builders::MayGetColumn<
                    freezing_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    freezing_procedures::temperature_k,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*temperature_k).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::freezing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::freezing_procedures::status_id::NAME,
                            crate::freezing_procedures::temperature_k::NAME,
                        ],
                        "status_id <> 'completed' OR temperature_k IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::namespace_id> for FreezingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::id> for FreezingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for FreezingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for FreezingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<freezing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl FreezingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> FreezingProcedureKey {
            FreezingProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `freezing_procedure_templates` row that
        /// foreign key `freezing_procedures
        /// (freezing_procedure_template_namespace_id,
        /// freezing_procedure_template_id) REFERENCES
        /// freezing_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn freezing_procedure_template_key(
            &self,
        ) -> ::aps_resources::FreezingProcedureTemplateKey {
            ::aps_resources::FreezingProcedureTemplateKey {
                namespace_id: self.freezing_procedure_template_namespace_id,
                id: self.freezing_procedure_template_id,
            }
        }
    }
    /// The primary key of a row of `freezing_procedures`.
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
    pub struct FreezingProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `freezing_procedures` row from one key on its
    /// builder.
    pub trait SetFreezingProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: FreezingProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: FreezingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetFreezingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezing_procedures::table>
            + ::diesel_builders::SetColumn<freezing_procedures::namespace_id>
            + ::diesel_builders::SetColumn<freezing_procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: FreezingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<freezing_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<freezing_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::procedures::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `freezing_procedures` row from one
    /// key on its builder.
    pub trait TrySetFreezingProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: FreezingProcedureKey,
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
            key: FreezingProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = freezing_procedures::table>
            + ::diesel_builders::TrySetColumn<freezing_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<freezing_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<freezing_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<freezing_procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedures::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::procedures::id>>::Error>,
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
            key: FreezingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<freezing_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<freezing_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::procedures::id>::try_set_column(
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
    impl From<FreezingProcedureKey> for ::aps_resources::ProcedureKey {
        #[inline]
        fn from(key: FreezingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<FreezingProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: FreezingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<FreezingProcedureKey>
        for (freezing_procedures::namespace_id, freezing_procedures::id)
    {
        type Output = <(
            freezing_procedures::namespace_id,
            freezing_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: FreezingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `freezing_procedure_template_namespace_id,
    /// freezing_procedure_template_id` columns of a `freezing_procedures` row
    /// from one key on its builder.
    pub trait SetFreezingProcedureFreezingProcedureTemplateKey: Sized {
        /// Sets `freezing_procedure_template_namespace_id`,
        /// `freezing_procedure_template_id` from `key`.
        fn freezing_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::FreezingProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `freezing_procedure_template_namespace_id`,
        /// `freezing_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn freezing_procedure_template_key(
            mut self,
            key: ::aps_resources::FreezingProcedureTemplateKey,
        ) -> Self {
            self.freezing_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetFreezingProcedureFreezingProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                freezing_procedures::freezing_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<freezing_procedures::freezing_procedure_template_id>,
    {
        #[inline]
        fn freezing_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::FreezingProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                freezing_procedures::freezing_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                freezing_procedures::freezing_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `freezing_procedure_template_namespace_id,
    /// freezing_procedure_template_id` columns of a `freezing_procedures` row
    /// from one key on its builder.
    pub trait TrySetFreezingProcedureFreezingProcedureTemplateKey: Sized {
        /// Checks and sets `freezing_procedure_template_namespace_id`,
        /// `freezing_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_freezing_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::FreezingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `freezing_procedure_template_namespace_id`,
        /// `freezing_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_freezing_procedure_template_key(
            mut self,
            key: ::aps_resources::FreezingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_freezing_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetFreezingProcedureFreezingProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                freezing_procedures::freezing_procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<freezing_procedures::freezing_procedure_template_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedures::freezing_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                freezing_procedures::freezing_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_freezing_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::FreezingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                freezing_procedures::freezing_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                freezing_procedures::freezing_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for freezing_procedures::table {
        type ProcedureTemplateTable = aps_resources::freezing_procedure_templates::table;
    }
    /// Shape of `freezing_procedures` the procedure runner renders.
    pub const FREEZING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "freezing_procedures",
            template_table_name: "freezing_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "temperature_k",
                label: Some("Measured temperature k."),
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kelvin),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedures,
        ::aps_resources::freezing_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedures,
        ::aps_resources::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        freezing_procedures,
        ::aps_resources::resources
    );
}
pub use freezing_procedures_model::*;
pub mod geopositioning_device_models_model {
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
    /// Catalog of geopositioning device model definitions.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = geopositioning_device_models)]
    pub struct GeopositioningDeviceModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from physical_asset_models.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::physical_asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::physical_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        geopositioning_device_models::namespace_id,
        geopositioning_device_models::id,
        geopositioning_device_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for GeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for GeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for GeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for GeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for GeopositioningDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for GeopositioningDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl GeopositioningDeviceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> GeopositioningDeviceModelKey {
            GeopositioningDeviceModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `geopositioning_device_models`.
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
    pub struct GeopositioningDeviceModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `geopositioning_device_models` row from one
    /// key on its builder.
    pub trait SetGeopositioningDeviceModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: GeopositioningDeviceModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: GeopositioningDeviceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_device_models::table>
            + ::diesel_builders::SetColumn<geopositioning_device_models::namespace_id>
            + ::diesel_builders::SetColumn<geopositioning_device_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: GeopositioningDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<geopositioning_device_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<geopositioning_device_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `geopositioning_device_models` row
    /// from one key on its builder.
    pub trait TrySetGeopositioningDeviceModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: GeopositioningDeviceModelKey,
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
            key: GeopositioningDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_device_models::table>
            + ::diesel_builders::TrySetColumn<geopositioning_device_models::namespace_id>
            + ::diesel_builders::TrySetColumn<geopositioning_device_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    geopositioning_device_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<geopositioning_device_models::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::asset_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::asset_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
                >>::Error,
            >,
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
            key: GeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<geopositioning_device_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<GeopositioningDeviceModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: GeopositioningDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<GeopositioningDeviceModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: GeopositioningDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<GeopositioningDeviceModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: GeopositioningDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<GeopositioningDeviceModelKey>
        for (geopositioning_device_models::namespace_id, geopositioning_device_models::id)
    {
        type Output = <(
            geopositioning_device_models::namespace_id,
            geopositioning_device_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: GeopositioningDeviceModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `geopositioning_device_models` the procedure runner renders.
    pub const GEOPOSITIONING_DEVICE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "geopositioning_device_models",
            asset_table_name: "physical_assets",
            model_column: "physical_asset_model_id",
            required: &[
                procedure_like::shape::ColumnShape {
                    name: "organization_namespace_id",
                    label: Some("Namespace of `organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: Some("connetto organization owning the row."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_namespace_id",
                    label: Some("Namespace of `physical_asset_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_id",
                    label: Some("Model of the asset, which must be a physical asset model."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_device_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_device_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_device_models,
        ::aps_resources::resources
    );
}
pub use geopositioning_device_models_model::*;
pub mod geopositioning_procedure_templates_model {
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
    /// Typed slots and parameters for geopositioning.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedure_templates))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (geopositioned_with_model_namespace_id, geopositioned_with_model_id),
            (
                ::aps_resources::geopositioning_device_models::namespace_id,
                ::aps_resources::geopositioning_device_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (geopositioned_asset_model_namespace_id, geopositioned_asset_model_id),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioned_with_slot_namespace_id,
                geopositioned_with_slot_id,
                namespace_id,
                id,
                geopositioned_with_model_namespace_id,
                geopositioned_with_model_id,
                geopositioned_with_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioned_asset_slot_namespace_id,
                geopositioned_asset_slot_id,
                namespace_id,
                id,
                geopositioned_asset_model_namespace_id,
                geopositioned_asset_model_id,
                geopositioned_asset_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioned_with_model_namespace_id,
                geopositioned_with_model_id,
                geopositioned_with_model_archived
            ),
            (
                ::aps_resources::geopositioning_device_models::namespace_id,
                ::aps_resources::geopositioning_device_models::id,
                ::aps_resources::geopositioning_device_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioned_asset_model_namespace_id,
                geopositioned_asset_model_id,
                geopositioned_asset_model_archived
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = geopositioning_procedure_templates)]
    pub struct GeopositioningProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `geopositioned_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `geopositioned_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `geopositioned_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `geopositioned_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_with_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `geopositioned_with` slot.
        #[table_model(generated)]
        geopositioned_with_slot_role_id: String,
        /// Namespace of `geopositioned_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_asset_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `geopositioned_asset` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_asset_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `geopositioned_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `geopositioned_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioned_asset_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `geopositioned_asset` slot.
        #[table_model(generated)]
        geopositioned_asset_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `geopositioned_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        geopositioned_with_model_archived: bool,
        /// Archive state of the row named by `geopositioned_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        geopositioned_asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        geopositioning_procedure_templates::namespace_id,
        geopositioning_procedure_templates::id,
        geopositioning_procedure_templates::archived
    );
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::namespace_id>
        for GeopositioningProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::id>
        for GeopositioningProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for GeopositioningProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for GeopositioningProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl GeopositioningProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> GeopositioningProcedureTemplateKey {
            GeopositioningProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `geopositioning_device_models` row that
        /// foreign key `geopositioning_procedure_templates
        /// (geopositioned_with_model_namespace_id, geopositioned_with_model_id)
        /// REFERENCES geopositioning_device_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn geopositioned_with_model_key(
            &self,
        ) -> ::aps_resources::GeopositioningDeviceModelKey {
            ::aps_resources::GeopositioningDeviceModelKey {
                namespace_id: self.geopositioned_with_model_namespace_id,
                id: self.geopositioned_with_model_id,
            }
        }
        /// Returns the key of the `physical_asset_models` row that foreign key
        /// `geopositioning_procedure_templates
        /// (geopositioned_asset_model_namespace_id,
        /// geopositioned_asset_model_id) REFERENCES physical_asset_models
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn geopositioned_asset_model_key(&self) -> ::aps_resources::PhysicalAssetModelKey {
            ::aps_resources::PhysicalAssetModelKey {
                namespace_id: self.geopositioned_asset_model_namespace_id,
                id: self.geopositioned_asset_model_id,
            }
        }
    }
    /// The primary key of a row of `geopositioning_procedure_templates`.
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
    pub struct GeopositioningProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `geopositioning_procedure_templates` row from
    /// one key on its builder.
    pub trait SetGeopositioningProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: GeopositioningProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: GeopositioningProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_procedure_templates::table>
            + ::diesel_builders::SetColumn<geopositioning_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<geopositioning_procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: GeopositioningProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                geopositioning_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<geopositioning_procedure_templates::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::procedure_templates::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a
    /// `geopositioning_procedure_templates` row from one key on its builder.
    pub trait TrySetGeopositioningProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: GeopositioningProcedureTemplateKey,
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
            key: GeopositioningProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<geopositioning_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<geopositioning_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<geopositioning_procedure_templates::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedure_templates::id,
                >>::Error,
            >,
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
            key: GeopositioningProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<GeopositioningProcedureTemplateKey> for ::aps_resources::ProcedureTemplateKey {
        #[inline]
        fn from(key: GeopositioningProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<GeopositioningProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: GeopositioningProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<GeopositioningProcedureTemplateKey>
        for (
            geopositioning_procedure_templates::namespace_id,
            geopositioning_procedure_templates::id,
        )
    {
        type Output =
            <(
                geopositioning_procedure_templates::namespace_id,
                geopositioning_procedure_templates::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: GeopositioningProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `geopositioned_with_model_namespace_id,
    /// geopositioned_with_model_id` columns of a
    /// `geopositioning_procedure_templates` row from one key on its builder.
    pub trait SetGeopositioningProcedureTemplateGeopositionedWithModelKey: Sized {
        /// Sets `geopositioned_with_model_namespace_id`,
        /// `geopositioned_with_model_id` from `key`.
        fn geopositioned_with_model_key_ref(
            &mut self,
            key: ::aps_resources::GeopositioningDeviceModelKey,
        ) -> &mut Self;
        /// Sets `geopositioned_with_model_namespace_id`,
        /// `geopositioned_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn geopositioned_with_model_key(
            mut self,
            key: ::aps_resources::GeopositioningDeviceModelKey,
        ) -> Self {
            self.geopositioned_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningProcedureTemplateGeopositionedWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                geopositioning_procedure_templates::geopositioned_with_model_namespace_id,
            > + ::diesel_builders::SetColumn<
                geopositioning_procedure_templates::geopositioned_with_model_id,
            >,
    {
        #[inline]
        fn geopositioned_with_model_key_ref(
            &mut self,
            key: ::aps_resources::GeopositioningDeviceModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                geopositioning_procedure_templates::geopositioned_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                geopositioning_procedure_templates::geopositioned_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `geopositioned_with_model_namespace_id,
    /// geopositioned_with_model_id` columns of a
    /// `geopositioning_procedure_templates` row from one key on its builder.
    pub trait TrySetGeopositioningProcedureTemplateGeopositionedWithModelKey: Sized {
        /// Checks and sets `geopositioned_with_model_namespace_id`,
        /// `geopositioned_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_geopositioned_with_model_key_ref(
            &mut self,
            key: ::aps_resources::GeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `geopositioned_with_model_namespace_id`,
        /// `geopositioned_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_geopositioned_with_model_key(
            mut self,
            key: ::aps_resources::GeopositioningDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_geopositioned_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningProcedureTemplateGeopositionedWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                geopositioning_procedure_templates::geopositioned_with_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                geopositioning_procedure_templates::geopositioned_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedure_templates::geopositioned_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedure_templates::geopositioned_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_geopositioned_with_model_key_ref(
            &mut self,
            key: ::aps_resources::GeopositioningDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedure_templates::geopositioned_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedure_templates::geopositioned_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `geopositioned_asset_model_namespace_id,
    /// geopositioned_asset_model_id` columns of a
    /// `geopositioning_procedure_templates` row from one key on its builder.
    pub trait SetGeopositioningProcedureTemplateGeopositionedAssetModelKey: Sized {
        /// Sets `geopositioned_asset_model_namespace_id`,
        /// `geopositioned_asset_model_id` from `key`.
        fn geopositioned_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> &mut Self;
        /// Sets `geopositioned_asset_model_namespace_id`,
        /// `geopositioned_asset_model_id` from `key`.
        #[inline]
        #[must_use]
        fn geopositioned_asset_model_key(
            mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Self {
            self.geopositioned_asset_model_key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningProcedureTemplateGeopositionedAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                geopositioning_procedure_templates::geopositioned_asset_model_namespace_id,
            > + ::diesel_builders::SetColumn<
                geopositioning_procedure_templates::geopositioned_asset_model_id,
            >,
    {
        #[inline]
        fn geopositioned_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                geopositioning_procedure_templates::geopositioned_asset_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                geopositioning_procedure_templates::geopositioned_asset_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `geopositioned_asset_model_namespace_id,
    /// geopositioned_asset_model_id` columns of a
    /// `geopositioning_procedure_templates` row from one key on its builder.
    pub trait TrySetGeopositioningProcedureTemplateGeopositionedAssetModelKey: Sized {
        /// Checks and sets `geopositioned_asset_model_namespace_id`,
        /// `geopositioned_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_geopositioned_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `geopositioned_asset_model_namespace_id`,
        /// `geopositioned_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_geopositioned_asset_model_key(
            mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_geopositioned_asset_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningProcedureTemplateGeopositionedAssetModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                geopositioning_procedure_templates::geopositioned_asset_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                geopositioning_procedure_templates::geopositioned_asset_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedure_templates::geopositioned_asset_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedure_templates::geopositioned_asset_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_geopositioned_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedure_templates::geopositioned_asset_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedure_templates::geopositioned_asset_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Shape of `geopositioning_procedure_templates` the procedure runner
    /// renders.
    pub const GEOPOSITIONING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "geopositioning_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "geopositioned_with",
                    role: procedure_like::shape::SlotRole::Instrument,
                    model_table_name: "geopositioning_device_models",
                    slot_column: "geopositioned_with_slot_id",
                    model_column: "geopositioned_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "geopositioned_asset",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "physical_asset_models",
                    slot_column: "geopositioned_asset_slot_id",
                    model_column: "geopositioned_asset_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedure_templates,
        ::aps_resources::geopositioning_device_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedure_templates,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedure_templates,
        ::aps_resources::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedure_templates,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedure_templates,
        ::aps_resources::resources
    );
}
pub use geopositioning_procedure_templates_model::*;
pub mod geopositioning_procedures_model {
    #[derive(
        Clone,
        Debug,
        PartialEq,
        ::serde::Serialize,
        ::serde::Deserialize,
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Recorded execution of a geopositioning template.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::procedures::namespace_id, ::aps_resources::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioning_procedure_template_namespace_id,
                geopositioning_procedure_template_id
            ),
            (
                ::aps_resources::geopositioning_procedure_templates::namespace_id,
                ::aps_resources::geopositioning_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                geopositioning_procedure_template_namespace_id,
                geopositioning_procedure_template_id,
                geopositioning_procedure_template_archived
            ),
            (
                ::aps_resources::geopositioning_procedure_templates::namespace_id,
                ::aps_resources::geopositioning_procedure_templates::id,
                ::aps_resources::geopositioning_procedure_templates::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = geopositioning_procedures)]
    pub struct GeopositioningProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `geopositioning_procedure_template_id`.
        #[same_as(aps_resources::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioning_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_resources::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        geopositioning_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_resources::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured geographic position in the WGS 84 reference system.
        #[infallible]
        #[diesel(sql_type = ::sqlitegis::diesel::Geography)]
        location: Option<::sqlitegis::diesel::GeographyValue>,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `geopositioning_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        geopositioning_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateRecord<geopositioning_procedures::table>
        for <geopositioning_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(location)) = (
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    geopositioning_procedures::location,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || location.as_ref().is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::geopositioning_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::geopositioning_procedures::status_id::NAME,
                            crate::geopositioning_procedures::location::NAME,
                        ],
                        "status_id <> 'completed' OR location IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::namespace_id>
        for GeopositioningProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::id> for GeopositioningProcedure {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for GeopositioningProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for GeopositioningProcedure {
        fn get_column_ref(
            &self,
        ) -> &<geopositioning_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl GeopositioningProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> GeopositioningProcedureKey {
            GeopositioningProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `geopositioning_procedure_templates` row that
        /// foreign key `geopositioning_procedures
        /// (geopositioning_procedure_template_namespace_id,
        /// geopositioning_procedure_template_id) REFERENCES
        /// geopositioning_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn geopositioning_procedure_template_key(
            &self,
        ) -> ::aps_resources::GeopositioningProcedureTemplateKey {
            ::aps_resources::GeopositioningProcedureTemplateKey {
                namespace_id: self.geopositioning_procedure_template_namespace_id,
                id: self.geopositioning_procedure_template_id,
            }
        }
    }
    /// The primary key of a row of `geopositioning_procedures`.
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
    pub struct GeopositioningProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `geopositioning_procedures` row from one key
    /// on its builder.
    pub trait SetGeopositioningProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: GeopositioningProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: GeopositioningProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_procedures::table>
            + ::diesel_builders::SetColumn<geopositioning_procedures::namespace_id>
            + ::diesel_builders::SetColumn<geopositioning_procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: GeopositioningProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<geopositioning_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<geopositioning_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::procedures::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `geopositioning_procedures` row
    /// from one key on its builder.
    pub trait TrySetGeopositioningProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: GeopositioningProcedureKey,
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
            key: GeopositioningProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = geopositioning_procedures::table>
            + ::diesel_builders::TrySetColumn<geopositioning_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<geopositioning_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedures::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::procedures::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: GeopositioningProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<GeopositioningProcedureKey> for ::aps_resources::ProcedureKey {
        #[inline]
        fn from(key: GeopositioningProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<GeopositioningProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: GeopositioningProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<GeopositioningProcedureKey>
        for (geopositioning_procedures::namespace_id, geopositioning_procedures::id)
    {
        type Output = <(
            geopositioning_procedures::namespace_id,
            geopositioning_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: GeopositioningProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `geopositioning_procedure_template_namespace_id,
    /// geopositioning_procedure_template_id` columns of a
    /// `geopositioning_procedures` row from one key on its builder.
    pub trait SetGeopositioningProcedureGeopositioningProcedureTemplateKey: Sized {
        /// Sets `geopositioning_procedure_template_namespace_id`,
        /// `geopositioning_procedure_template_id` from `key`.
        fn geopositioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::GeopositioningProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `geopositioning_procedure_template_namespace_id`,
        /// `geopositioning_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn geopositioning_procedure_template_key(
            mut self,
            key: ::aps_resources::GeopositioningProcedureTemplateKey,
        ) -> Self {
            self.geopositioning_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetGeopositioningProcedureGeopositioningProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                geopositioning_procedures::geopositioning_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<
                geopositioning_procedures::geopositioning_procedure_template_id,
            >,
    {
        #[inline]
        fn geopositioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::GeopositioningProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                geopositioning_procedures::geopositioning_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                geopositioning_procedures::geopositioning_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `geopositioning_procedure_template_namespace_id,
    /// geopositioning_procedure_template_id` columns of a
    /// `geopositioning_procedures` row from one key on its builder.
    pub trait TrySetGeopositioningProcedureGeopositioningProcedureTemplateKey: Sized {
        /// Checks and sets `geopositioning_procedure_template_namespace_id`,
        /// `geopositioning_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_geopositioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::GeopositioningProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `geopositioning_procedure_template_namespace_id`,
        /// `geopositioning_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_geopositioning_procedure_template_key(
            mut self,
            key: ::aps_resources::GeopositioningProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_geopositioning_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGeopositioningProcedureGeopositioningProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                geopositioning_procedures::geopositioning_procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                geopositioning_procedures::geopositioning_procedure_template_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedures::geopositioning_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                geopositioning_procedures::geopositioning_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_geopositioning_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::GeopositioningProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedures::geopositioning_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                geopositioning_procedures::geopositioning_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for geopositioning_procedures::table {
        type ProcedureTemplateTable = aps_resources::geopositioning_procedure_templates::table;
    }
    /// Shape of `geopositioning_procedures` the procedure runner renders.
    pub const GEOPOSITIONING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "geopositioning_procedures",
            template_table_name: "geopositioning_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "location",
                label: Some("Measured geographic position in the WGS 84 reference system."),
                sql_type: procedure_like::shape::SqlType::GeographyPoint,
                unit: None,
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedures,
        ::aps_resources::geopositioning_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedures,
        ::aps_resources::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        geopositioning_procedures,
        ::aps_resources::resources
    );
}
pub use geopositioning_procedures_model::*;
pub mod grants_model {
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
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(resource_namespace_id, resource_id, grantee_namespace_id, grantee_id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                resource_namespace_id,
                resource_id,
                resource_archived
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
    #[table_model(
        foreign_key(
            (grantee_namespace_id, grantee_id, grantee_kind),
            (
                ::aps_organizations::grantees::namespace_id,
                ::aps_organizations::grantees::id,
                ::aps_organizations::grantees::kind
            )
        )
    )]
    #[diesel(table_name = grants)]
    pub struct Grant {
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        grantee_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        grantee_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::aps_authz_grantee_kind::sql_types::GranteeKind)]
        grantee_kind: ::aps_authz_grantee_kind::GranteeKind,
        #[infallible]
        #[diesel(sql_type = ::aps_authz_role::sql_types::Role)]
        role: ::aps_authz_role::Role,
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: Option<::rosetta_utc::TimestampUTC>,
        #[table_model(generated)]
        resource_archived: bool,
    }
    impl ::diesel_builders::ValidateRecord<grants::table>
        for <grants::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(grantee_kind), Some(role)) = (
                <Self as diesel_builders::MayGetColumn<grants::grantee_kind>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<grants::role>>::may_get_column_ref(self),
            ) && !((((*grantee_kind != ::aps_authz_grantee_kind::GranteeKind::Everyone)
                && (*grantee_kind != ::aps_authz_grantee_kind::GranteeKind::SignedIn))
                && (*grantee_kind != ::aps_authz_grantee_kind::GranteeKind::Link))
                || (*role < ::aps_authz_role::Role::Admin))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::grants::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::grants::grantee_kind::NAME, crate::grants::role::NAME],
                    "grantee_kind NOT IN ('everyone'::authz.grantee_kind, 'signed_in'::authz.grantee_kind, 'link'::authz.grantee_kind) OR role < 'admin'::authz.role",
                ));
            }
            Ok(())
        }
    }
    impl Grant {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> GrantKey {
            GrantKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                grantee_namespace_id: self.grantee_namespace_id,
                grantee_id: self.grantee_id,
            }
        }
    }
    /// The primary key of a row of `grants`.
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
    pub struct GrantKey {
        /// The `resource_namespace_id` column of the key.
        pub resource_namespace_id: ::rosetta_uuid::Uuid,
        /// The `resource_id` column of the key.
        pub resource_id: ::rosetta_uuid::Uuid,
        /// The `grantee_namespace_id` column of the key.
        pub grantee_namespace_id: ::rosetta_uuid::Uuid,
        /// The `grantee_id` column of the key.
        pub grantee_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `grants` row from one key on its builder.
    pub trait SetGrantKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: GrantKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: GrantKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetGrantKey for T
    where
        T: ::diesel::associations::HasTable<Table = grants::table>
            + ::diesel_builders::SetColumn<grants::resource_namespace_id>
            + ::diesel_builders::SetColumn<grants::resource_id>
            + ::diesel_builders::SetColumn<grants::grantee_namespace_id>
            + ::diesel_builders::SetColumn<grants::grantee_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: GrantKey) -> &mut Self {
            ::diesel_builders::SetColumn::<grants::resource_namespace_id>::set_column(
                self,
                key.resource_namespace_id,
            );
            ::diesel_builders::SetColumn::<grants::resource_id>::set_column(self, key.resource_id);
            ::diesel_builders::SetColumn::<grants::grantee_namespace_id>::set_column(
                self,
                key.grantee_namespace_id,
            );
            ::diesel_builders::SetColumn::<grants::grantee_id>::set_column(self, key.grantee_id);
            self
        }
    }
    /// Checks and sets the primary key of a `grants` row from one key on its
    /// builder.
    pub trait TrySetGrantKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: GrantKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(mut self, key: GrantKey) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGrantKey for T
    where
        T: ::diesel::associations::HasTable<Table = grants::table>
            + ::diesel_builders::TrySetColumn<grants::resource_namespace_id>
            + ::diesel_builders::TrySetColumn<grants::resource_id>
            + ::diesel_builders::TrySetColumn<grants::grantee_namespace_id>
            + ::diesel_builders::TrySetColumn<grants::grantee_id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<grants::resource_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<grants::resource_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<grants::grantee_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<grants::grantee_id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: GrantKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<grants::resource_namespace_id>::try_set_column(
                self,
                key.resource_namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<grants::resource_id>::try_set_column(
                self,
                key.resource_id,
            )?;
            ::diesel_builders::TrySetColumn::<grants::grantee_namespace_id>::try_set_column(
                self,
                key.grantee_namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<grants::grantee_id>::try_set_column(
                self,
                key.grantee_id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<GrantKey>
        for (
            grants::resource_namespace_id,
            grants::resource_id,
            grants::grantee_namespace_id,
            grants::grantee_id,
        )
    {
        type Output = <(
            grants::resource_namespace_id,
            grants::resource_id,
            grants::grantee_namespace_id,
            grants::grantee_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: GrantKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.resource_namespace_id,
                    key.resource_id,
                    key.grantee_namespace_id,
                    key.grantee_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(grants, ::aps_organizations::grantees);
    ::diesel::allow_tables_to_appear_in_same_query!(grants, ::aps_resources::resources);
}
pub use grants_model::*;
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
pub mod photograph_models_model {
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
    /// Digital models describing image files.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::digital_asset_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::digital_asset_models::namespace_id,
                ::aps_resources::digital_asset_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = photograph_models)]
    pub struct PhotographModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Model inherited from the digital model catalog.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::digital_asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::digital_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Image media type pinned to the digital model.
        #[same_as(aps_resources::digital_asset_models::mime_type)]
        mime_type: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::digital_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        photograph_models::namespace_id,
        photograph_models::id,
        photograph_models::archived
    );
    impl ::diesel_builders::ValidateColumn<photograph_models::mime_type>
        for <photograph_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(mime_type: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                let text = mime_type.as_str();
                'like: {
                    let mut rest = text.chars();
                    if !(rest.next() == Some('i')
                        && rest.next() == Some('m')
                        && rest.next() == Some('a')
                        && rest.next() == Some('g')
                        && rest.next() == Some('e')
                        && rest.next() == Some('/'))
                    {
                        break 'like false;
                    }
                    true
                }
            }) {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::photograph_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::photograph_models::mime_type::NAME],
                    "mime_type LIKE 'image/%'",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for PhotographModel {
        fn get_column_ref(
            &self,
        ) -> &<photograph_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for PhotographModel {
        fn get_column_ref(
            &self,
        ) -> &<photograph_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::digital_asset_models::namespace_id>
        for PhotographModel
    {
        fn get_column_ref(
            &self,
        ) -> &<photograph_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::digital_asset_models::id> for PhotographModel {
        fn get_column_ref(
            &self,
        ) -> &<photograph_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PhotographModel {
        fn get_column_ref(
            &self,
        ) -> &<photograph_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PhotographModel {
        fn get_column_ref(
            &self,
        ) -> &<photograph_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PhotographModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PhotographModelKey {
            PhotographModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `photograph_models`.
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
    pub struct PhotographModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `photograph_models` row from one key on its
    /// builder.
    pub trait SetPhotographModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PhotographModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PhotographModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPhotographModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = photograph_models::table>
            + ::diesel_builders::SetColumn<photograph_models::namespace_id>
            + ::diesel_builders::SetColumn<photograph_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::digital_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::digital_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PhotographModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<photograph_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<photograph_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::digital_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::digital_asset_models::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `photograph_models` row from one
    /// key on its builder.
    pub trait TrySetPhotographModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PhotographModelKey,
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
            key: PhotographModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = photograph_models::table>
            + ::diesel_builders::TrySetColumn<photograph_models::namespace_id>
            + ::diesel_builders::TrySetColumn<photograph_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::digital_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::digital_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<photograph_models::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<photograph_models::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::asset_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::asset_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::digital_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::digital_asset_models::id,
                >>::Error,
            >,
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
            key: PhotographModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<photograph_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<photograph_models::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::digital_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::digital_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<PhotographModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: PhotographModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhotographModelKey> for ::aps_resources::DigitalAssetModelKey {
        #[inline]
        fn from(key: PhotographModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhotographModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PhotographModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PhotographModelKey>
        for (photograph_models::namespace_id, photograph_models::id)
    {
        type Output = <(
            photograph_models::namespace_id,
            photograph_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PhotographModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `photograph_models` the procedure runner renders.
    pub const PHOTOGRAPH_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "photograph_models",
            asset_table_name: "photographs",
            model_column: "photograph_model_id",
            required: &[
                procedure_like::shape::ColumnShape {
                    name: "organization_namespace_id",
                    label: Some("Namespace of `organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: Some("Organization containing this resource."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "photograph_model_namespace_id",
                    label: Some("Namespace of `photograph_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "photograph_model_id",
                    label: Some("Image model instantiated by this photograph."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_models,
        ::aps_resources::digital_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(photograph_models, ::aps_resources::resources);
}
pub use photograph_models_model::*;
pub mod physical_asset_models_model {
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
    #[table_model(ancestors(aps_resources::resources, aps_resources::asset_models))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = physical_asset_models)]
    pub struct PhysicalAssetModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the asset model this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row.
        #[same_as(aps_resources::asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        physical_asset_models::namespace_id,
        physical_asset_models::id,
        physical_asset_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for PhysicalAssetModel
    {
        fn get_column_ref(
            &self,
        ) -> &<physical_asset_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for PhysicalAssetModel {
        fn get_column_ref(
            &self,
        ) -> &<physical_asset_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PhysicalAssetModel {
        fn get_column_ref(
            &self,
        ) -> &<physical_asset_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PhysicalAssetModel {
        fn get_column_ref(
            &self,
        ) -> &<physical_asset_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PhysicalAssetModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PhysicalAssetModelKey {
            PhysicalAssetModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `physical_asset_models`.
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
    pub struct PhysicalAssetModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `physical_asset_models` row from one key on
    /// its builder.
    pub trait SetPhysicalAssetModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PhysicalAssetModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PhysicalAssetModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPhysicalAssetModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = physical_asset_models::table>
            + ::diesel_builders::SetColumn<physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PhysicalAssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<physical_asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<physical_asset_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `physical_asset_models` row from
    /// one key on its builder.
    pub trait TrySetPhysicalAssetModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PhysicalAssetModelKey,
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
            key: PhysicalAssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhysicalAssetModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = physical_asset_models::table>
            + ::diesel_builders::TrySetColumn<physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<physical_asset_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<physical_asset_models::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::asset_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::asset_models::id>>::Error,
        >,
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
            key: PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<physical_asset_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<physical_asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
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
    impl From<PhysicalAssetModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: PhysicalAssetModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhysicalAssetModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PhysicalAssetModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PhysicalAssetModelKey>
        for (physical_asset_models::namespace_id, physical_asset_models::id)
    {
        type Output = <(
            physical_asset_models::namespace_id,
            physical_asset_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PhysicalAssetModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `physical_asset_models` the procedure runner renders.
    pub const PHYSICAL_ASSET_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "physical_asset_models",
            asset_table_name: "physical_assets",
            model_column: "physical_asset_model_id",
            required: &[
                procedure_like::shape::ColumnShape {
                    name: "organization_namespace_id",
                    label: Some("Namespace of `organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: Some("connetto organization owning the row."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_namespace_id",
                    label: Some("Namespace of `physical_asset_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "physical_asset_model_id",
                    label: Some("Model of the asset, which must be a physical asset model."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        physical_asset_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        physical_asset_models,
        ::aps_resources::resources
    );
}
pub use physical_asset_models_model::*;
pub mod procedure_parameter_values_model {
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
    /// The value a procedure records for a parameter its template declares. The
    /// status is a copy of the procedure's, kept by the cascade.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        procedure_namespace_id,
        procedure_id,
        parameter_namespace_id,
        parameter_id
    ))]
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
                ::aps_resources::procedures::namespace_id,
                ::aps_resources::procedures::id,
                ::aps_resources::procedures::procedure_template_namespace_id,
                ::aps_resources::procedures::procedure_template_id,
                ::aps_resources::procedures::status_id,
                ::aps_resources::procedures::organization_namespace_id,
                ::aps_resources::procedures::organization_id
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
                ::aps_resources::procedure_template_parameters::namespace_id,
                ::aps_resources::procedure_template_parameters::id,
                ::aps_resources::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_resources::procedure_template_parameters::procedure_template_id,
                ::aps_resources::procedure_template_parameters::value_kind_id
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
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::archived
            )
        )
    )]
    #[diesel(table_name = procedure_parameter_values)]
    pub struct ProcedureParameterValue {
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Procedure recording the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parameter_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_namespace_id: ::rosetta_uuid::Uuid,
        /// Parameter of the procedure's template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parameter_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Status of the procedure, kept equal by the cascade.
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Kind of the parameter's value.
        #[infallible]
        value_kind_id: String,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Value of a number parameter, in the parameter's unit.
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
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::number_value>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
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
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_parameter_values::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*number_value)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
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
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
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
    impl ::diesel_builders::ValidateRecord<procedure_parameter_values::table>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(number_value), Some(value_kind_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::number_value,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::value_kind_id,
                    >>::may_get_column_ref(self),
                )
                && (*number_value).is_some() != (value_kind_id.as_str() == "number")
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
            if let (Some(text_value), Some(value_kind_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::text_value,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_parameter_values::value_kind_id,
                    >>::may_get_column_ref(self),
                )
                && text_value.as_deref().is_some() != (value_kind_id.as_str() == "text")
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
            }
        }
    }
    /// The primary key of a row of `procedure_parameter_values`.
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
    pub struct ProcedureParameterValueKey {
        /// The `procedure_namespace_id` column of the key.
        pub procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// The `procedure_id` column of the key.
        pub procedure_id: ::rosetta_uuid::Uuid,
        /// The `parameter_namespace_id` column of the key.
        pub parameter_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parameter_id` column of the key.
        pub parameter_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_parameter_values` row from one key
    /// on its builder.
    pub trait SetProcedureParameterValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureParameterValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<procedure_parameter_values::procedure_namespace_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::procedure_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::parameter_namespace_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::parameter_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureParameterValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::procedure_namespace_id,
            >::set_column(self, key.procedure_namespace_id);
            ::diesel_builders::SetColumn::<procedure_parameter_values::procedure_id>::set_column(
                self,
                key.procedure_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::parameter_namespace_id,
            >::set_column(self, key.parameter_namespace_id);
            ::diesel_builders::SetColumn::<procedure_parameter_values::parameter_id>::set_column(
                self,
                key.parameter_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_parameter_values` row
    /// from one key on its builder.
    pub trait TrySetProcedureParameterValueKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureParameterValueKey,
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
            key: ProcedureParameterValueKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureParameterValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_parameter_values::table>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::procedure_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::procedure_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::parameter_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::parameter_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::procedure_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_parameter_values::procedure_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::parameter_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_parameter_values::parameter_id,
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
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureParameterValueKey>
        for (
            procedure_parameter_values::procedure_namespace_id,
            procedure_parameter_values::procedure_id,
            procedure_parameter_values::parameter_namespace_id,
            procedure_parameter_values::parameter_id,
        )
    {
        type Output = <(
            procedure_parameter_values::procedure_namespace_id,
            procedure_parameter_values::procedure_id,
            procedure_parameter_values::parameter_namespace_id,
            procedure_parameter_values::parameter_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureParameterValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.procedure_namespace_id,
                    key.procedure_id,
                    key.parameter_namespace_id,
                    key.parameter_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_parameter_values,
        ::aps_resources::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_parameter_values,
        ::aps_resources::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_parameter_values,
        ::aps_resources::resources
    );
}
pub use procedure_parameter_values_model::*;
pub mod procedure_statuses_model {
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
    /// Lifecycle of a procedure. The triggers in 005-procedures enforce which
    /// transitions are allowed.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = procedure_statuses)]
    pub struct ProcedureStatus {
        /// Status name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<procedure_statuses::id>
        for <procedure_statuses::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedure_statuses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_statuses::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedure_statuses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedure_statuses::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use procedure_statuses_model::*;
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
    #[diesel(belongs_to(aps_resources::ParameterValueKind, foreign_key = value_kind_id))]
    #[diesel(belongs_to(aps_resources::QuantityKind, foreign_key = quantity_kind_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key((value_kind_id), (::aps_resources::parameter_value_kinds::id))
    )]
    #[table_model(
        foreign_key((quantity_kind_id), (::aps_resources::quantity_kinds::id))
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
                organization_namespace_id,
                organization_id,
                procedure_template_namespace_id,
                procedure_template_id,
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
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_parameters::procedure_template_namespace_id,
        procedure_template_parameters::procedure_template_id,
        procedure_template_parameters::name
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_parameters::namespace_id,
        procedure_template_parameters::id,
        procedure_template_parameters::procedure_template_namespace_id,
        procedure_template_parameters::procedure_template_id,
        procedure_template_parameters::value_kind_id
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
            if ::sql_values::postgres::PgFloat8::from(*default_number)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::default_number::NAME],
                        "default_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*default_number)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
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
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(minimum_number: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*minimum_number)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::minimum_number::NAME],
                        "minimum_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*minimum_number)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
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
        for <procedure_template_parameters::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(maximum_number: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*maximum_number)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_parameters::maximum_number::NAME],
                        "maximum_number > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*maximum_number)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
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
                maximum_number.as_ref().is_some_and(|maximum_number| {
                    ::sql_values::postgres::PgFloat8::from(*minimum_number)
                        > ::sql_values::postgres::PgFloat8::from(*maximum_number)
                })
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
                    minimum_number.as_ref().is_some_and(|minimum_number| {
                        ::sql_values::postgres::PgFloat8::from(*default_number)
                            < ::sql_values::postgres::PgFloat8::from(*minimum_number)
                    })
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
                    maximum_number.as_ref().is_some_and(|maximum_number| {
                        ::sql_values::postgres::PgFloat8::from(*default_number)
                            > ::sql_values::postgres::PgFloat8::from(*maximum_number)
                    })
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
        ::aps_resources::parameter_value_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_resources::quantity_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_parameters,
        ::aps_resources::resources
    );
}
pub use procedure_template_parameters_model::*;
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
    /// Binds a slot of a step's child template to a slot of the parent
    /// template, so the child procedure must use the asset the parent procedure
    /// binds there. Two steps bound to one parent slot share that asset. The
    /// parent slot may narrow the child slot's model, and the pair of roles
    /// must be admitted by `slot_role_pairs`. A parent slot is produced by at
    /// most one child slot and consumed by at most one.
    #[diesel(primary_key(
        step_namespace_id,
        step_id,
        parent_template_namespace_id,
        parent_template_id,
        child_slot_namespace_id,
        child_slot_id
    ))]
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
                organization_id
            ),
            (
                ::aps_resources::procedure_template_steps::namespace_id,
                ::aps_resources::procedure_template_steps::id,
                ::aps_resources::procedure_template_steps::parent_template_namespace_id,
                ::aps_resources::procedure_template_steps::parent_template_id,
                ::aps_resources::procedure_template_steps::child_template_namespace_id,
                ::aps_resources::procedure_template_steps::child_template_id,
                ::aps_resources::procedure_template_steps::organization_namespace_id,
                ::aps_resources::procedure_template_steps::organization_id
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
                child_role_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id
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
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_asset_model_namespace_id,
                parent_asset_model_id,
                child_asset_model_namespace_id,
                child_asset_model_id
            ),
            (
                ::aps_resources::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_resources::asset_model_ancestors::descendant_model_id,
                ::aps_resources::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_resources::asset_model_ancestors::ancestor_model_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (child_role_id, parent_role_id),
            (
                ::aps_resources::slot_role_pairs::child_role_id,
                ::aps_resources::slot_role_pairs::parent_role_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                parent_template_namespace_id,
                parent_template_id,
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
        /// Template the step runs.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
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
            }
        }
        /// Returns the key of the `asset_model_ancestors` row that foreign key
        /// `procedure_template_slot_bindings (parent_asset_model_namespace_id,
        /// parent_asset_model_id, child_asset_model_namespace_id,
        /// child_asset_model_id) REFERENCES asset_model_ancestors
        /// (descendant_model_namespace_id, descendant_model_id,
        /// ancestor_model_namespace_id, ancestor_model_id)` references.
        #[inline]
        #[must_use]
        pub fn asset_model_ancestor_key(&self) -> ::aps_resources::AssetModelAncestorKey {
            ::aps_resources::AssetModelAncestorKey {
                descendant_model_namespace_id: self.parent_asset_model_namespace_id,
                descendant_model_id: self.parent_asset_model_id,
                ancestor_model_namespace_id: self.child_asset_model_namespace_id,
                ancestor_model_id: self.child_asset_model_id,
            }
        }
        /// Returns the key of the `slot_role_pairs` row that foreign key
        /// `procedure_template_slot_bindings (child_role_id, parent_role_id)
        /// REFERENCES slot_role_pairs (child_role_id, parent_role_id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn slot_role_pair_key(&self) -> ::aps_resources::SlotRolePairKey {
            ::aps_resources::SlotRolePairKey {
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
            + ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_slot_id>,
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
        )
    {
        type Output = <(
            procedure_template_slot_bindings::step_namespace_id,
            procedure_template_slot_bindings::step_id,
            procedure_template_slot_bindings::parent_template_namespace_id,
            procedure_template_slot_bindings::parent_template_id,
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
                    key.step_namespace_id,
                    key.step_id,
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.child_slot_namespace_id,
                    key.child_slot_id,
                ),
            )
        }
    }
    /// Sets the `parent_asset_model_namespace_id, parent_asset_model_id,
    /// child_asset_model_namespace_id, child_asset_model_id` columns of a
    /// `procedure_template_slot_bindings` row from one key on its builder.
    pub trait SetProcedureTemplateSlotBindingAssetModelAncestorKey: Sized {
        /// Sets `parent_asset_model_namespace_id`, `parent_asset_model_id`,
        /// `child_asset_model_namespace_id`, `child_asset_model_id` from `key`.
        fn asset_model_ancestor_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelAncestorKey,
        ) -> &mut Self;
        /// Sets `parent_asset_model_namespace_id`, `parent_asset_model_id`,
        /// `child_asset_model_namespace_id`, `child_asset_model_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_model_ancestor_key(mut self, key: ::aps_resources::AssetModelAncestorKey) -> Self {
            self.asset_model_ancestor_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateSlotBindingAssetModelAncestorKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_slot_bindings::parent_asset_model_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_slot_bindings::parent_asset_model_id>
            + ::diesel_builders::SetColumn<
                procedure_template_slot_bindings::child_asset_model_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_slot_bindings::child_asset_model_id>,
    {
        #[inline]
        fn asset_model_ancestor_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelAncestorKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_asset_model_namespace_id,
            >::set_column(self, key.descendant_model_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::parent_asset_model_id,
            >::set_column(self, key.descendant_model_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_asset_model_namespace_id,
            >::set_column(self, key.ancestor_model_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_slot_bindings::child_asset_model_id,
            >::set_column(self, key.ancestor_model_id);
            self
        }
    }
    /// Sets the `child_role_id, parent_role_id` columns of a
    /// `procedure_template_slot_bindings` row from one key on its builder.
    pub trait SetProcedureTemplateSlotBindingSlotRolePairKey: Sized {
        /// Sets `child_role_id`, `parent_role_id` from `key`.
        fn slot_role_pair_key_ref(&mut self, key: ::aps_resources::SlotRolePairKey) -> &mut Self;
        /// Sets `child_role_id`, `parent_role_id` from `key`.
        #[inline]
        #[must_use]
        fn slot_role_pair_key(mut self, key: ::aps_resources::SlotRolePairKey) -> Self {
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
        fn slot_role_pair_key_ref(&mut self, key: ::aps_resources::SlotRolePairKey) -> &mut Self {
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
        ::aps_resources::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_resources::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_resources::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_resources::slot_role_pairs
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
    #[diesel(belongs_to(aps_resources::SlotRole, foreign_key = role_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((role_id), (::aps_resources::slot_roles::id)))]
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
    #[table_model(
        foreign_key(
            (asset_model_namespace_id, asset_model_id, asset_model_archived),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                procedure_template_namespace_id,
                procedure_template_id,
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
        /// What the procedure does to the bound assets.
        #[infallible]
        role_id: String,
        /// Fewest assets a completed procedure binds.
        #[table_model(database_default)]
        minimum_count: i32,
        /// Most assets a procedure binds. NULL leaves the number unbounded.
        #[infallible]
        maximum_count: Option<i32>,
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
        procedure_template_slots::procedure_template_namespace_id,
        procedure_template_slots::procedure_template_id,
        procedure_template_slots::name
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
        procedure_template_slots::asset_model_id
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
            if let (Some(maximum_count), Some(minimum_count)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_slots::maximum_count,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_slots::minimum_count,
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
                Some(placed_into_slot_namespace_id),
                Some(placed_into_slot_id),
                Some(namespace_id),
                Some(id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::placed_into_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::placed_into_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::id,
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
                        "(placed_into_slot_namespace_id, placed_into_slot_id) <> (namespace_id, id)",
                    ),
                );
            }
            if let (
                Some(retrieved_from_slot_namespace_id),
                Some(retrieved_from_slot_id),
                Some(namespace_id),
                Some(id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::retrieved_from_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::retrieved_from_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_slots::id,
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
                        "(retrieved_from_slot_namespace_id, retrieved_from_slot_id) <> (namespace_id, id)",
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
        /// Returns the key of the `asset_models` row that foreign key
        /// `procedure_template_slots (asset_model_namespace_id, asset_model_id)
        /// REFERENCES asset_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn asset_model_key(&self) -> ::aps_resources::AssetModelKey {
            ::aps_resources::AssetModelKey {
                namespace_id: self.asset_model_namespace_id,
                id: self.asset_model_id,
            }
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
    /// Sets the `asset_model_namespace_id, asset_model_id` columns of a
    /// `procedure_template_slots` row from one key on its builder.
    pub trait SetProcedureTemplateSlotAssetModelKey: Sized {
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
    impl<T> SetProcedureTemplateSlotAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_template_slots::asset_model_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_slots::asset_model_id>,
    {
        #[inline]
        fn asset_model_key_ref(&mut self, key: ::aps_resources::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_slots::asset_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_slots::asset_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `asset_model_namespace_id, asset_model_id` columns
    /// of a `procedure_template_slots` row from one key on its builder.
    pub trait TrySetProcedureTemplateSlotAssetModelKey: Sized {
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
    impl<T> TrySetProcedureTemplateSlotAssetModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<procedure_template_slots::asset_model_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_slots::asset_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_slots::asset_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_slots::asset_model_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_slots::asset_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_slots::asset_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slots,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slots,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slots,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slots,
        ::aps_resources::slot_roles
    );
}
pub use procedure_template_slots_model::*;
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
        successor_step_id
    ))]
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
                predecessor_step_namespace_id,
                predecessor_step_id,
                parent_template_namespace_id,
                parent_template_id,
                predecessor_position,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_steps::namespace_id,
                ::aps_resources::procedure_template_steps::id,
                ::aps_resources::procedure_template_steps::parent_template_namespace_id,
                ::aps_resources::procedure_template_steps::parent_template_id,
                ::aps_resources::procedure_template_steps::position,
                ::aps_resources::procedure_template_steps::organization_namespace_id,
                ::aps_resources::procedure_template_steps::organization_id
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
                ::aps_resources::procedure_template_steps::namespace_id,
                ::aps_resources::procedure_template_steps::id,
                ::aps_resources::procedure_template_steps::parent_template_namespace_id,
                ::aps_resources::procedure_template_steps::parent_template_id,
                ::aps_resources::procedure_template_steps::position,
                ::aps_resources::procedure_template_steps::organization_namespace_id,
                ::aps_resources::procedure_template_steps::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                parent_template_namespace_id,
                parent_template_id,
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
            + ::diesel_builders::SetColumn<procedure_template_step_edges::successor_step_id>,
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
            > + ::diesel_builders::TrySetColumn<procedure_template_step_edges::successor_step_id>,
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
        )
    {
        type Output = <(
            procedure_template_step_edges::predecessor_step_namespace_id,
            procedure_template_step_edges::predecessor_step_id,
            procedure_template_step_edges::parent_template_namespace_id,
            procedure_template_step_edges::parent_template_id,
            procedure_template_step_edges::successor_step_namespace_id,
            procedure_template_step_edges::successor_step_id,
        ) as ::diesel::expression_methods::EqAll<(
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
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_edges,
        ::aps_resources::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_edges,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_edges,
        ::aps_resources::resources
    );
}
pub use procedure_template_step_edges_model::*;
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
    /// The value a parent template fixes for a parameter of a step's child
    /// template, replacing the child's default in that step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        step_namespace_id,
        step_id,
        parent_template_namespace_id,
        parent_template_id,
        parameter_namespace_id,
        parameter_id
    ))]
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
                organization_id
            ),
            (
                ::aps_resources::procedure_template_steps::namespace_id,
                ::aps_resources::procedure_template_steps::id,
                ::aps_resources::procedure_template_steps::parent_template_namespace_id,
                ::aps_resources::procedure_template_steps::parent_template_id,
                ::aps_resources::procedure_template_steps::child_template_namespace_id,
                ::aps_resources::procedure_template_steps::child_template_id,
                ::aps_resources::procedure_template_steps::organization_namespace_id,
                ::aps_resources::procedure_template_steps::organization_id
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
                value_kind_id
            ),
            (
                ::aps_resources::procedure_template_parameters::namespace_id,
                ::aps_resources::procedure_template_parameters::id,
                ::aps_resources::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_resources::procedure_template_parameters::procedure_template_id,
                ::aps_resources::procedure_template_parameters::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                parent_template_namespace_id,
                parent_template_id,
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
        /// Namespace of `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step runs.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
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
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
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
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::step_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_parameters::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::parameter_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::parameter_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateStepParameterKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::step_namespace_id,
            >::set_column(self, key.step_namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_step_parameters::step_id>::set_column(
                self,
                key.step_id,
            );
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
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `procedure_template_step_parameters` row from one key on its builder.
    pub trait TrySetProcedureTemplateStepParameterKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureTemplateStepParameterKey,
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
            key: ProcedureTemplateStepParameterKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStepParameterKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_step_parameters::table>
            + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::step_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::step_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::parent_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::parent_template_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::parameter_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::parameter_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_step_parameters::step_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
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
        )
    {
        type Output = <(
            procedure_template_step_parameters::step_namespace_id,
            procedure_template_step_parameters::step_id,
            procedure_template_step_parameters::parent_template_namespace_id,
            procedure_template_step_parameters::parent_template_id,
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
                    key.step_namespace_id,
                    key.step_id,
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.parameter_namespace_id,
                    key.parameter_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_resources::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_resources::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_resources::resources
    );
}
pub use procedure_template_step_parameters_model::*;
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
    /// A step runs a published child template inside a parent template. The
    /// same child may run in several steps of one parent, told apart by the
    /// step name. Steps with equal `position` may run in parallel. A step with
    /// a repeat slot runs once for every asset the parent procedure binds to
    /// that slot.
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
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id,
                ::aps_resources::procedure_templates::organization_namespace_id,
                ::aps_resources::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (child_template_namespace_id, child_template_id),
            (
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                repeat_slot_namespace_id,
                repeat_slot_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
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
            (child_template_namespace_id, child_template_id, child_template_archived),
            (
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id,
                ::aps_resources::procedure_templates::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                parent_template_namespace_id,
                parent_template_id,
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
        /// Namespace of `child_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the step runs.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Name, unique within the parent template.
        name: String,
        /// What the step achieves within the parent.
        description: Option<String>,
        /// Order of the step. A predecessor sits at a strictly lower position.
        position: i32,
        /// An optional step may be left without a completed procedure.
        #[table_model(database_default)]
        #[infallible]
        optional: bool,
        /// Namespace of `repeat_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        repeat_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent slot whose every bound asset gets its own run of the step.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        repeat_slot_id: Option<::rosetta_uuid::Uuid>,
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
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::name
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
        procedure_template_steps::position,
        procedure_template_steps::organization_namespace_id,
        procedure_template_steps::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::child_template_namespace_id,
        procedure_template_steps::child_template_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_template_steps::namespace_id,
        procedure_template_steps::id,
        procedure_template_steps::parent_template_namespace_id,
        procedure_template_steps::parent_template_id,
        procedure_template_steps::child_template_namespace_id,
        procedure_template_steps::child_template_id,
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
            if let (Some(repeat_slot_namespace_id), Some(repeat_slot_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::repeat_slot_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_template_steps::repeat_slot_id,
                    >>::may_get_column_ref(self),
                )
                && (*repeat_slot_namespace_id).is_none() != (*repeat_slot_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::repeat_slot_namespace_id::NAME,
                            crate::procedure_template_steps::repeat_slot_id::NAME,
                        ],
                        "(repeat_slot_namespace_id IS NULL) = (repeat_slot_id IS NULL)",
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
                    procedure_template_steps::parent_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::parent_template_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::child_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::child_template_id,
                >>::may_get_column_ref(self),
            ) && ((*parent_template_namespace_id == *child_template_namespace_id)
                && (*parent_template_id == *child_template_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_steps::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_steps::parent_template_namespace_id::NAME,
                            crate::procedure_template_steps::child_template_namespace_id::NAME,
                            crate::procedure_template_steps::parent_template_id::NAME,
                            crate::procedure_template_steps::child_template_id::NAME,
                        ],
                        "(parent_template_namespace_id, parent_template_id) <> (child_template_namespace_id, child_template_id)",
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
        /// Returns the key of the `procedure_templates` row that foreign key
        /// `procedure_template_steps (child_template_namespace_id,
        /// child_template_id) REFERENCES procedure_templates (namespace_id,
        /// id)` references.
        #[inline]
        #[must_use]
        pub fn child_template_key(&self) -> ::aps_resources::ProcedureTemplateKey {
            ::aps_resources::ProcedureTemplateKey {
                namespace_id: self.child_template_namespace_id,
                id: self.child_template_id,
            }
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
    /// Sets the `child_template_namespace_id, child_template_id` columns of a
    /// `procedure_template_steps` row from one key on its builder.
    pub trait SetProcedureTemplateStepChildTemplateKey: Sized {
        /// Sets `child_template_namespace_id`, `child_template_id` from `key`.
        fn child_template_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `child_template_namespace_id`, `child_template_id` from `key`.
        #[inline]
        #[must_use]
        fn child_template_key(mut self, key: ::aps_resources::ProcedureTemplateKey) -> Self {
            self.child_template_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateStepChildTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<procedure_template_steps::child_template_namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_steps::child_template_id>,
    {
        #[inline]
        fn child_template_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_steps::child_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_steps::child_template_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `child_template_namespace_id, child_template_id`
    /// columns of a `procedure_template_steps` row from one key on its builder.
    pub trait TrySetProcedureTemplateStepChildTemplateKey: Sized {
        /// Checks and sets `child_template_namespace_id`, `child_template_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_child_template_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `child_template_namespace_id`, `child_template_id`
        /// from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_child_template_key(
            mut self,
            key: ::aps_resources::ProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_child_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureTemplateStepChildTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<procedure_template_steps::child_template_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_template_steps::child_template_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_template_steps::child_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_template_steps::child_template_id,
                >>::Error,
            >,
    {
        #[inline]
        fn try_child_template_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedure_template_steps::child_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_template_steps::child_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_resources::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_steps,
        ::aps_resources::resources
    );
}
pub use procedure_template_steps_model::*;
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
    #[diesel(belongs_to(aps_resources::ProcedureTemplateState, foreign_key = state_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key((state_id), (::aps_resources::procedure_template_states::id))
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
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
                previous_version_archived
            ),
            (
                procedure_templates::namespace_id,
                procedure_templates::id,
                procedure_templates::archived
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
        procedure_templates::project_namespace_id,
        procedure_templates::project_id,
        procedure_templates::name,
        procedure_templates::version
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
            if let (Some(previous_version_id), Some(version)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::previous_version_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_templates::version,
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
                        "version = previous_version + 1",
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
        ::aps_resources::procedure_template_states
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
pub mod procedures_model {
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
    /// A procedure is one execution of a published template. A composite
    /// template runs as a parent procedure whose children each execute one of
    /// its steps, once, or once per asset of the step's repeat slot.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_resources::TableName, foreign_key = table_name_id))]
    #[diesel(belongs_to(aps_resources::ProcedureStatus, foreign_key = status_id))]
    #[diesel(belongs_to(aps_organizations::User, foreign_key = performed_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(foreign_key((status_id), (::aps_resources::procedure_statuses::id)))]
    #[table_model(foreign_key((performed_by_id), (::aps_organizations::users::id)))]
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
                procedures::namespace_id,
                procedures::id,
                procedures::procedure_template_namespace_id,
                procedures::procedure_template_id,
                procedures::organization_namespace_id,
                procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_procedure_namespace_id,
                parent_procedure_id,
                root_procedure_namespace_id,
                root_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedures::namespace_id,
                procedures::id,
                procedures::root_procedure_namespace_id,
                procedures::root_procedure_id,
                procedures::organization_namespace_id,
                procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_procedure_namespace_id,
                parent_procedure_id,
                project_namespace_id,
                project_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedures::namespace_id,
                procedures::id,
                procedures::project_namespace_id,
                procedures::project_id,
                procedures::organization_namespace_id,
                procedures::organization_id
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
                procedure_template_namespace_id,
                procedure_template_id
            ),
            (
                ::aps_resources::procedure_template_steps::namespace_id,
                ::aps_resources::procedure_template_steps::id,
                ::aps_resources::procedure_template_steps::parent_template_namespace_id,
                ::aps_resources::procedure_template_steps::parent_template_id,
                ::aps_resources::procedure_template_steps::child_template_namespace_id,
                ::aps_resources::procedure_template_steps::child_template_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                procedure_template_namespace_id,
                procedure_template_id,
                procedure_template_archived
            ),
            (
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id,
                ::aps_resources::procedure_templates::archived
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
                parent_procedure_archived
            ),
            (
                procedures::organization_namespace_id,
                procedures::organization_id,
                procedures::namespace_id,
                procedures::id,
                procedures::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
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
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = procedures)]
    pub struct Procedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the connetto `resource` of kind `'ownable'` this
        /// procedure extends.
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
        /// connetto project holding the procedure.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Most concrete APS table holding this procedure.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template the procedure executes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_template_id: ::rosetta_uuid::Uuid,
        /// Lifecycle status, `planned`, `in_progress`, `completed`, `aborted`
        /// or `skipped`. Only a step is skipped, and skipping a non-optional
        /// step records a deviation whose reason is in `note`.
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Procedure whose step this procedure executes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Template of the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// The step of the parent template this procedure executes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `root_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        root_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Top-level procedure of the run this procedure belongs to, itself for
        /// a procedure without a parent.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        root_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `repeat_procedure_asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        repeat_procedure_asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent binding of the repeat slot this run of a repeated step is
        /// for.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        repeat_procedure_asset_id: Option<::rosetta_uuid::Uuid>,
        /// When the procedure is planned to happen.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        planned_for: Option<::rosetta_utc::TimestampUTC>,
        /// When the procedure started, by the clock of the device that recorded
        /// it, which uploads the change later when offline. A time entered by
        /// hand may lie earlier, and none lies beyond the clock tolerance
        /// ahead.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        started_at: Option<::rosetta_utc::TimestampUTC>,
        /// When the procedure completed, was aborted or was skipped, by the
        /// same device clock and under the same bound as `started_at`.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        ended_at: Option<::rosetta_utc::TimestampUTC>,
        /// connetto user who performed the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        performed_by_id: Option<::rosetta_uuid::Uuid>,
        /// Free-text note, editable in every status.
        note: Option<String>,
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
        /// Archive state of the row named by `procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        procedure_template_archived: bool,
        /// Archive state of the row named by `parent_procedure_id`.
        #[table_model(database_default)]
        #[infallible]
        parent_procedure_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::procedure_template_namespace_id,
        procedures::procedure_template_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::procedure_template_namespace_id,
        procedures::procedure_template_id,
        procedures::status_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::root_procedure_namespace_id,
        procedures::root_procedure_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::parent_procedure_namespace_id,
        procedures::parent_procedure_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::project_namespace_id,
        procedures::project_id,
        procedures::organization_namespace_id,
        procedures::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::namespace_id,
        procedures::id,
        procedures::archived
    );
    ::diesel_builders::prelude::unique_index!(
        procedures::organization_namespace_id,
        procedures::organization_id,
        procedures::namespace_id,
        procedures::id,
        procedures::archived
    );
    impl ::diesel_builders::ValidateColumn<procedures::started_at>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(started_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *started_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::started_at::NAME],
                    "started_at <= now() + INTERVAL '5 minutes'",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedures::ended_at>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(ended_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *ended_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::ended_at::NAME],
                    "ended_at <= now() + INTERVAL '5 minutes'",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedures::note>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(note: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if note.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedures::note::NAME,
                ));
            }
            if note.chars().count() > 65536usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedures::note::NAME,
                    65536usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<procedures::kind>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<procedures::table>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(parent_procedure_namespace_id),
                Some(parent_procedure_id),
                Some(namespace_id),
                Some(id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*parent_procedure_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*parent_procedure_id)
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
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_namespace_id::NAME,
                            crate::procedures::namespace_id::NAME,
                            crate::procedures::parent_procedure_id::NAME,
                            crate::procedures::id::NAME,
                        ],
                        "(parent_procedure_namespace_id, parent_procedure_id) <> (namespace_id, id)",
                    ),
                );
            }
            if let (Some(parent_procedure_id), Some(step_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::step_id,
                >>::may_get_column_ref(self),
            ) && (*parent_procedure_id).is_none() != (*step_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_id::NAME,
                            crate::procedures::step_id::NAME,
                        ],
                        "(parent_procedure_id IS NULL) = (step_id IS NULL)",
                    ),
                );
            }
            if let (Some(parent_procedure_id), Some(parent_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_template_id,
                >>::may_get_column_ref(self),
            ) && (*parent_procedure_id).is_none() != (*parent_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_id::NAME,
                            crate::procedures::parent_template_id::NAME,
                        ],
                        "(parent_procedure_id IS NULL) = (parent_template_id IS NULL)",
                    ),
                );
            }
            if let (Some(repeat_procedure_asset_id), Some(step_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::repeat_procedure_asset_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::step_id,
                >>::may_get_column_ref(self),
            ) && !((*repeat_procedure_asset_id).is_none() || (*step_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::repeat_procedure_asset_id::NAME,
                            crate::procedures::step_id::NAME,
                        ],
                        "repeat_procedure_asset_id IS NULL OR step_id IS NOT NULL",
                    ),
                );
            }
            if let (Some(status_id), Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "planned")
                || ((*started_at).is_none() && (*ended_at).is_none()))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                    ],
                    "status_id <> 'planned' OR (started_at IS NULL AND ended_at IS NULL)",
                ));
            }
            if let (Some(status_id), Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "in_progress")
                || ((*started_at).is_some() && (*ended_at).is_none()))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                    ],
                    "status_id <> 'in_progress' OR (started_at IS NOT NULL AND ended_at IS NULL)",
                ));
            }
            if let (Some(status_id), Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "completed")
                || ((*started_at).is_some() && (*ended_at).is_some()))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                    ],
                    "status_id <> 'completed' OR (started_at IS NOT NULL AND ended_at IS NOT NULL)",
                ));
            }
            if let (Some(status_id), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "aborted") || (*ended_at).is_some())
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::status_id::NAME, crate::procedures::ended_at::NAME],
                    "status_id <> 'aborted' OR ended_at IS NOT NULL",
                ));
            }
            if let (Some(status_id), Some(step_id), Some(started_at), Some(ended_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::step_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
            ) && !((status_id.as_str() != "skipped")
                || (((*step_id).is_some() && (*started_at).is_none()) && (*ended_at).is_some()))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::step_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                    ],
                    "status_id <> 'skipped' OR (step_id IS NOT NULL AND started_at IS NULL AND ended_at IS NOT NULL)",
                ));
            }
            if let (
                Some(parent_procedure_id),
                Some(root_procedure_namespace_id),
                Some(root_procedure_id),
                Some(namespace_id),
                Some(id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::root_procedure_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::root_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::id,
                >>::may_get_column_ref(self),
            )
                && (*parent_procedure_id).is_none()
                    != ((*root_procedure_namespace_id == *namespace_id)
                        && (*root_procedure_id == *id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_id::NAME,
                            crate::procedures::root_procedure_namespace_id::NAME,
                            crate::procedures::namespace_id::NAME,
                            crate::procedures::root_procedure_id::NAME,
                            crate::procedures::id::NAME,
                        ],
                        "(parent_procedure_id IS NULL) = ((root_procedure_namespace_id, root_procedure_id) = (namespace_id, id))",
                    ),
                );
            }
            if let (Some(ended_at), Some(started_at)) = (
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
            ) && ended_at.as_ref().is_some_and(|ended_at| {
                started_at.as_ref().is_some_and(|started_at| ended_at < started_at)
            }) {
                return Err(::validation_errors::ValidationError::greater_than(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedures::ended_at::NAME,
                    crate::procedures::started_at::NAME,
                ));
            }
            if let (Some(status_id), Some(performed_by_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_id,
                >>::may_get_column_ref(self),
            )
                && !(((status_id.as_str() != "in_progress")
                    && (status_id.as_str() != "completed"))
                    || (*performed_by_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::status_id::NAME,
                            crate::procedures::performed_by_id::NAME,
                        ],
                        "status_id NOT IN ('in_progress', 'completed') OR performed_by_id IS NOT NULL",
                    ),
                );
            }
            if let (Some(parent_procedure_namespace_id), Some(parent_procedure_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_procedure_id,
                >>::may_get_column_ref(self),
            )
                && (*parent_procedure_namespace_id).is_none()
                    != (*parent_procedure_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_procedure_namespace_id::NAME,
                            crate::procedures::parent_procedure_id::NAME,
                        ],
                        "(parent_procedure_namespace_id IS NULL) = (parent_procedure_id IS NULL)",
                    ),
                );
            }
            if let (Some(parent_template_namespace_id), Some(parent_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::parent_template_id,
                >>::may_get_column_ref(self),
            )
                && (*parent_template_namespace_id).is_none()
                    != (*parent_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::parent_template_namespace_id::NAME,
                            crate::procedures::parent_template_id::NAME,
                        ],
                        "(parent_template_namespace_id IS NULL) = (parent_template_id IS NULL)",
                    ),
                );
            }
            if let (Some(step_namespace_id), Some(step_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::step_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::step_id,
                >>::may_get_column_ref(self),
            ) && (*step_namespace_id).is_none() != (*step_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::step_namespace_id::NAME,
                            crate::procedures::step_id::NAME,
                        ],
                        "(step_namespace_id IS NULL) = (step_id IS NULL)",
                    ),
                );
            }
            if let (Some(repeat_procedure_asset_namespace_id), Some(repeat_procedure_asset_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedures::repeat_procedure_asset_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedures::repeat_procedure_asset_id,
                    >>::may_get_column_ref(self),
                )
                && (*repeat_procedure_asset_namespace_id).is_none()
                    != (*repeat_procedure_asset_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::repeat_procedure_asset_namespace_id::NAME,
                        crate::procedures::repeat_procedure_asset_id::NAME,
                    ],
                    "(repeat_procedure_asset_namespace_id IS NULL) = (repeat_procedure_asset_id IS NULL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Procedure {
        fn get_column_ref(
            &self,
        ) -> &<procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Procedure {
        fn get_column_ref(
            &self,
        ) -> &<procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Procedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureKey {
            ProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `procedure_templates` row that foreign key
        /// `procedures (procedure_template_namespace_id, procedure_template_id)
        /// REFERENCES procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn procedure_template_key(&self) -> ::aps_resources::ProcedureTemplateKey {
            ::aps_resources::ProcedureTemplateKey {
                namespace_id: self.procedure_template_namespace_id,
                id: self.procedure_template_id,
            }
        }
    }
    /// The primary key of a row of `procedures`.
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
    pub struct ProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedures` row from one key on its builder.
    pub trait SetProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedures::table>
            + ::diesel_builders::SetColumn<procedures::namespace_id>
            + ::diesel_builders::SetColumn<procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `procedures` row from one key on
    /// its builder.
    pub trait TrySetProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureKey,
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
            key: ProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedures::table>
            + ::diesel_builders::TrySetColumn<procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedures::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedures::id>>::Error>,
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
            key: ProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<procedures::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<ProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureKey>
        for (procedures::namespace_id, procedures::id)
    {
        type Output =
            <(procedures::namespace_id, procedures::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `procedure_template_namespace_id, procedure_template_id`
    /// columns of a `procedures` row from one key on its builder.
    pub trait SetProcedureProcedureTemplateKey: Sized {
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
    impl<T> SetProcedureProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<procedures::procedure_template_namespace_id>
            + ::diesel_builders::SetColumn<procedures::procedure_template_id>,
    {
        #[inline]
        fn procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<procedures::procedure_template_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::procedure_template_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `procedure_template_namespace_id,
    /// procedure_template_id` columns of a `procedures` row from one key on its
    /// builder.
    pub trait TrySetProcedureProcedureTemplateKey: Sized {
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
    impl<T> TrySetProcedureProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<procedures::procedure_template_namespace_id>
            + ::diesel_builders::TrySetColumn<procedures::procedure_template_id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedures::procedure_template_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedures::procedure_template_id>>::Error,
        >,
    {
        #[inline]
        fn try_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::ProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                procedures::procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedures::procedure_template_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for procedures::table {
        type ProcedureTemplateTable = aps_resources::procedure_templates::table;
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_resources::procedure_statuses
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_resources::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_resources::table_names);
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_organizations::users);
}
pub use procedures_model::*;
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
pub mod resources_model {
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
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_organizations::User, foreign_key = created_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id),
            (
                ::aps_organizations::organizations::namespace_id,
                ::aps_organizations::organizations::id
            )
        )
    )]
    #[table_model(foreign_key((created_by_id), (::aps_organizations::users::id)))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                parent_namespace_id,
                parent_id,
                parent_kind,
                parent_archived
            ),
            (
                resources::organization_namespace_id,
                resources::organization_id,
                resources::namespace_id,
                resources::id,
                resources::kind,
                resources::archived
            )
        )
    )]
    #[diesel(table_name = resources)]
    pub struct Resource {
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_namespace_id: Option<::rosetta_uuid::Uuid>,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_id: Option<::rosetta_uuid::Uuid>,
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        parent_kind: Option<::aps_authz_resource_kind::ResourceKind>,
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        created_by_id: Option<::rosetta_uuid::Uuid>,
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        archived_at: Option<::rosetta_utc::TimestampUTC>,
        #[table_model(generated)]
        parent_archived: bool,
        #[table_model(generated)]
        inherits_archive: bool,
        #[table_model(generated)]
        archived: bool,
        #[table_model(database_default)]
        #[infallible]
        writers_can_share: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        resources::organization_namespace_id,
        resources::organization_id,
        resources::namespace_id,
        resources::id,
        resources::archived
    );
    ::diesel_builders::prelude::unique_index!(
        resources::organization_namespace_id,
        resources::organization_id,
        resources::namespace_id,
        resources::id,
        resources::kind,
        resources::archived
    );
    ::diesel_builders::prelude::unique_index!(
        resources::namespace_id,
        resources::id,
        resources::parent_namespace_id,
        resources::parent_id
    );
    impl ::diesel_builders::ValidateRecord<resources::table>
        for <resources::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(parent_namespace_id), Some(parent_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    resources::parent_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::parent_id,
                >>::may_get_column_ref(self),
            ) && (*parent_namespace_id).is_none() != (*parent_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::resources::parent_namespace_id::NAME,
                            crate::resources::parent_id::NAME,
                        ],
                        "(parent_namespace_id IS NULL) = (parent_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(parent_namespace_id),
                Some(parent_id),
                Some(namespace_id),
                Some(id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    resources::parent_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::parent_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*parent_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*parent_id).zip(Some(*id)).map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::resources::parent_namespace_id::NAME,
                            crate::resources::namespace_id::NAME,
                            crate::resources::parent_id::NAME,
                            crate::resources::id::NAME,
                        ],
                        "(parent_namespace_id, parent_id) <> (namespace_id, id)",
                    ),
                );
            }
            if let (
                Some(kind),
                Some(namespace_id),
                Some(id),
                Some(organization_namespace_id),
                Some(organization_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    resources::kind,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::organization_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::organization_id,
                >>::may_get_column_ref(self),
            )
                && (*kind == ::aps_authz_resource_kind::ResourceKind::Organization)
                    != ((*namespace_id == *organization_namespace_id)
                        && (*id == *organization_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::resources::kind::NAME,
                            crate::resources::namespace_id::NAME,
                            crate::resources::organization_namespace_id::NAME,
                            crate::resources::id::NAME,
                            crate::resources::organization_id::NAME,
                        ],
                        "(kind = 'organization'::authz.resource_kind) = ((namespace_id, id) = (organization_namespace_id, organization_id))",
                    ),
                );
            }
            if let (Some(kind), Some(parent_id)) = (
                <Self as diesel_builders::MayGetColumn<resources::kind>>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<resources::parent_id>>::may_get_column_ref(
                    self,
                ),
            ) && (*kind == ::aps_authz_resource_kind::ResourceKind::Organization)
                != (*parent_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::resources::kind::NAME, crate::resources::parent_id::NAME],
                    "(kind = 'organization'::authz.resource_kind) = (parent_id IS NULL)",
                ));
            }
            if let (Some(kind), Some(created_by_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    resources::kind,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::created_by_id,
                >>::may_get_column_ref(self),
            )
                && (*kind == ::aps_authz_resource_kind::ResourceKind::Ownable)
                    != (*created_by_id).is_some()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::resources::kind::NAME,
                            crate::resources::created_by_id::NAME,
                        ],
                        "(kind = 'ownable'::authz.resource_kind) = (created_by_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl Resource {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ResourceKey {
            ResourceKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `organizations` row that foreign key
        /// `resources (organization_namespace_id, organization_id) REFERENCES
        /// organizations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
            ::aps_organizations::OrganizationKey {
                namespace_id: self.organization_namespace_id,
                id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `resources`.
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
    pub struct ResourceKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `resources` row from one key on its builder.
    pub trait SetResourceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ResourceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ResourceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetResourceKey for T
    where
        T: ::diesel::associations::HasTable<Table = resources::table>
            + ::diesel_builders::SetColumn<resources::namespace_id>
            + ::diesel_builders::SetColumn<resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ResourceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<resources::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<resources::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `resources` row from one key on its
    /// builder.
    pub trait TrySetResourceKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ResourceKey,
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
            key: ResourceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetResourceKey for T
    where
        T: ::diesel::associations::HasTable<Table = resources::table>
            + ::diesel_builders::TrySetColumn<resources::namespace_id>
            + ::diesel_builders::TrySetColumn<resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<resources::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ResourceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<resources::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<resources::id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ResourceKey> for (resources::namespace_id, resources::id) {
        type Output =
            <(resources::namespace_id, resources::id) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ResourceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `resources` row from one key on its builder.
    pub trait SetResourceOrganizationKey: Sized {
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self;
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        #[inline]
        #[must_use]
        fn organization_key(mut self, key: ::aps_organizations::OrganizationKey) -> Self {
            self.organization_key_ref(key);
            self
        }
    }
    impl<T> SetResourceOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<resources::organization_namespace_id>
            + ::diesel_builders::SetColumn<resources::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<resources::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<resources::organization_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `organization_namespace_id, organization_id` columns
    /// of a `resources` row from one key on its builder.
    pub trait TrySetResourceOrganizationKey: Sized {
        /// Checks and sets `organization_namespace_id`, `organization_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `organization_namespace_id`, `organization_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_organization_key(
            mut self,
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_organization_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetResourceOrganizationKey for T
    where
        T: ::diesel_builders::TrySetColumn<resources::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<resources::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<resources::organization_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<resources::organization_id>>::Error>,
    {
        #[inline]
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                resources::organization_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<resources::organization_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(resources, ::aps_organizations::organizations);
    ::diesel::allow_tables_to_appear_in_same_query!(resources, ::aps_organizations::users);
}
pub use resources_model::*;
pub mod retrieval_procedure_templates_model {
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
    /// Typed slots and parameters for retrieval.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedure_templates))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (retrieved_from_model_namespace_id, retrieved_from_model_id),
            (
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (retrieved_asset_model_namespace_id, retrieved_asset_model_id),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_from_slot_namespace_id,
                retrieved_from_slot_id,
                namespace_id,
                id,
                retrieved_from_model_namespace_id,
                retrieved_from_model_id,
                retrieved_from_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_asset_slot_namespace_id,
                retrieved_asset_slot_id,
                namespace_id,
                id,
                retrieved_asset_model_namespace_id,
                retrieved_asset_model_id,
                retrieved_asset_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_asset_slot_namespace_id,
                retrieved_asset_slot_id,
                namespace_id,
                id,
                retrieved_from_slot_namespace_id,
                retrieved_from_slot_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::retrieved_from_slot_namespace_id,
                ::aps_resources::procedure_template_slots::retrieved_from_slot_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_from_model_namespace_id,
                retrieved_from_model_id,
                retrieved_from_model_archived
            ),
            (
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id,
                ::aps_resources::container_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_asset_model_namespace_id,
                retrieved_asset_model_id,
                retrieved_asset_model_archived
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = retrieval_procedure_templates)]
    pub struct RetrievalProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieved_from_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `retrieved_from` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieved_from_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `retrieved_from` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `retrieved_from` slot.
        #[table_model(generated)]
        retrieved_from_slot_role_id: String,
        /// Namespace of `retrieved_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `retrieved_asset` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieved_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `retrieved_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `retrieved_asset` slot.
        #[table_model(generated)]
        retrieved_asset_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `retrieved_from_model_id`.
        #[table_model(database_default)]
        #[infallible]
        retrieved_from_model_archived: bool,
        /// Archive state of the row named by `retrieved_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        retrieved_asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        retrieval_procedure_templates::namespace_id,
        retrieval_procedure_templates::id,
        retrieval_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateRecord<retrieval_procedure_templates::table>
        for <retrieval_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(retrieved_from_slot_namespace_id),
                Some(retrieved_from_slot_id),
                Some(retrieved_asset_slot_namespace_id),
                Some(retrieved_asset_slot_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    retrieval_procedure_templates::retrieved_from_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    retrieval_procedure_templates::retrieved_from_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    retrieval_procedure_templates::retrieved_asset_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    retrieval_procedure_templates::retrieved_asset_slot_id,
                >>::may_get_column_ref(self),
            ) && ((*retrieved_from_slot_namespace_id == *retrieved_asset_slot_namespace_id)
                && (*retrieved_from_slot_id == *retrieved_asset_slot_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::retrieval_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::retrieval_procedure_templates::retrieved_from_slot_namespace_id::NAME,
                            crate::retrieval_procedure_templates::retrieved_asset_slot_namespace_id::NAME,
                            crate::retrieval_procedure_templates::retrieved_from_slot_id::NAME,
                            crate::retrieval_procedure_templates::retrieved_asset_slot_id::NAME,
                        ],
                        "(retrieved_from_slot_namespace_id, retrieved_from_slot_id) <> (retrieved_asset_slot_namespace_id, retrieved_asset_slot_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::namespace_id>
        for RetrievalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::id>
        for RetrievalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for RetrievalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for RetrievalProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl RetrievalProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> RetrievalProcedureTemplateKey {
            RetrievalProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `container_models` row that foreign key
        /// `retrieval_procedure_templates (retrieved_from_model_namespace_id,
        /// retrieved_from_model_id) REFERENCES container_models (namespace_id,
        /// id)` references.
        #[inline]
        #[must_use]
        pub fn retrieved_from_model_key(&self) -> ::aps_resources::ContainerModelKey {
            ::aps_resources::ContainerModelKey {
                namespace_id: self.retrieved_from_model_namespace_id,
                id: self.retrieved_from_model_id,
            }
        }
        /// Returns the key of the `physical_asset_models` row that foreign key
        /// `retrieval_procedure_templates (retrieved_asset_model_namespace_id,
        /// retrieved_asset_model_id) REFERENCES physical_asset_models
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn retrieved_asset_model_key(&self) -> ::aps_resources::PhysicalAssetModelKey {
            ::aps_resources::PhysicalAssetModelKey {
                namespace_id: self.retrieved_asset_model_namespace_id,
                id: self.retrieved_asset_model_id,
            }
        }
    }
    /// The primary key of a row of `retrieval_procedure_templates`.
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
    pub struct RetrievalProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `retrieval_procedure_templates` row from one
    /// key on its builder.
    pub trait SetRetrievalProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: RetrievalProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: RetrievalProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetRetrievalProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = retrieval_procedure_templates::table>
            + ::diesel_builders::SetColumn<retrieval_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<retrieval_procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: RetrievalProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<retrieval_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<retrieval_procedure_templates::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::procedure_templates::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `retrieval_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetRetrievalProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: RetrievalProcedureTemplateKey,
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
            key: RetrievalProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetRetrievalProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = retrieval_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<retrieval_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<retrieval_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    retrieval_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<retrieval_procedure_templates::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedure_templates::id,
                >>::Error,
            >,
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
            key: RetrievalProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                retrieval_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<retrieval_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<RetrievalProcedureTemplateKey> for ::aps_resources::ProcedureTemplateKey {
        #[inline]
        fn from(key: RetrievalProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<RetrievalProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: RetrievalProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<RetrievalProcedureTemplateKey>
        for (retrieval_procedure_templates::namespace_id, retrieval_procedure_templates::id)
    {
        type Output = <(
            retrieval_procedure_templates::namespace_id,
            retrieval_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: RetrievalProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `retrieved_from_model_namespace_id, retrieved_from_model_id`
    /// columns of a `retrieval_procedure_templates` row from one key on its
    /// builder.
    pub trait SetRetrievalProcedureTemplateRetrievedFromModelKey: Sized {
        /// Sets `retrieved_from_model_namespace_id`, `retrieved_from_model_id`
        /// from `key`.
        fn retrieved_from_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> &mut Self;
        /// Sets `retrieved_from_model_namespace_id`, `retrieved_from_model_id`
        /// from `key`.
        #[inline]
        #[must_use]
        fn retrieved_from_model_key(mut self, key: ::aps_resources::ContainerModelKey) -> Self {
            self.retrieved_from_model_key_ref(key);
            self
        }
    }
    impl<T> SetRetrievalProcedureTemplateRetrievedFromModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                retrieval_procedure_templates::retrieved_from_model_namespace_id,
            > + ::diesel_builders::SetColumn<retrieval_procedure_templates::retrieved_from_model_id>,
    {
        #[inline]
        fn retrieved_from_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                retrieval_procedure_templates::retrieved_from_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                retrieval_procedure_templates::retrieved_from_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `retrieved_from_model_namespace_id,
    /// retrieved_from_model_id` columns of a `retrieval_procedure_templates`
    /// row from one key on its builder.
    pub trait TrySetRetrievalProcedureTemplateRetrievedFromModelKey: Sized {
        /// Checks and sets `retrieved_from_model_namespace_id`,
        /// `retrieved_from_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_retrieved_from_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `retrieved_from_model_namespace_id`,
        /// `retrieved_from_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_retrieved_from_model_key(
            mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_retrieved_from_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetRetrievalProcedureTemplateRetrievedFromModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                retrieval_procedure_templates::retrieved_from_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<retrieval_procedure_templates::retrieved_from_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                retrieval_procedure_templates::retrieved_from_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                retrieval_procedure_templates::retrieved_from_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_retrieved_from_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                retrieval_procedure_templates::retrieved_from_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                retrieval_procedure_templates::retrieved_from_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `retrieved_asset_model_namespace_id, retrieved_asset_model_id`
    /// columns of a `retrieval_procedure_templates` row from one key on its
    /// builder.
    pub trait SetRetrievalProcedureTemplateRetrievedAssetModelKey: Sized {
        /// Sets `retrieved_asset_model_namespace_id`,
        /// `retrieved_asset_model_id` from `key`.
        fn retrieved_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> &mut Self;
        /// Sets `retrieved_asset_model_namespace_id`,
        /// `retrieved_asset_model_id` from `key`.
        #[inline]
        #[must_use]
        fn retrieved_asset_model_key(
            mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Self {
            self.retrieved_asset_model_key_ref(key);
            self
        }
    }
    impl<T> SetRetrievalProcedureTemplateRetrievedAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                retrieval_procedure_templates::retrieved_asset_model_namespace_id,
            > + ::diesel_builders::SetColumn<retrieval_procedure_templates::retrieved_asset_model_id>,
    {
        #[inline]
        fn retrieved_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                retrieval_procedure_templates::retrieved_asset_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                retrieval_procedure_templates::retrieved_asset_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `retrieved_asset_model_namespace_id,
    /// retrieved_asset_model_id` columns of a `retrieval_procedure_templates`
    /// row from one key on its builder.
    pub trait TrySetRetrievalProcedureTemplateRetrievedAssetModelKey: Sized {
        /// Checks and sets `retrieved_asset_model_namespace_id`,
        /// `retrieved_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_retrieved_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `retrieved_asset_model_namespace_id`,
        /// `retrieved_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_retrieved_asset_model_key(
            mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_retrieved_asset_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetRetrievalProcedureTemplateRetrievedAssetModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                retrieval_procedure_templates::retrieved_asset_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<retrieval_procedure_templates::retrieved_asset_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                retrieval_procedure_templates::retrieved_asset_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                retrieval_procedure_templates::retrieved_asset_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_retrieved_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                retrieval_procedure_templates::retrieved_asset_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                retrieval_procedure_templates::retrieved_asset_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Shape of `retrieval_procedure_templates` the procedure runner renders.
    pub const RETRIEVAL_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "retrieval_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "retrieved_from",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "container_models",
                    slot_column: "retrieved_from_slot_id",
                    model_column: "retrieved_from_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "retrieved_asset",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "physical_asset_models",
                    slot_column: "retrieved_asset_slot_id",
                    model_column: "retrieved_asset_model_id",
                    placed_into: None,
                    retrieved_from: Some("retrieved_from"),
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_resources::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_resources::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_resources::resources
    );
}
pub use retrieval_procedure_templates_model::*;
pub mod retrieval_procedures_model {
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
    /// Recorded execution of a retrieval template.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::procedures::namespace_id, ::aps_resources::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (retrieval_procedure_template_namespace_id, retrieval_procedure_template_id),
            (
                ::aps_resources::retrieval_procedure_templates::namespace_id,
                ::aps_resources::retrieval_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieval_procedure_template_namespace_id,
                retrieval_procedure_template_id,
                retrieval_procedure_template_archived
            ),
            (
                ::aps_resources::retrieval_procedure_templates::namespace_id,
                ::aps_resources::retrieval_procedure_templates::id,
                ::aps_resources::retrieval_procedure_templates::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = retrieval_procedures)]
    pub struct RetrievalProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieval_procedure_template_id`.
        #[same_as(aps_resources::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_resources::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_resources::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `retrieval_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        retrieval_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::namespace_id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl RetrievalProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> RetrievalProcedureKey {
            RetrievalProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `retrieval_procedure_templates` row that
        /// foreign key `retrieval_procedures
        /// (retrieval_procedure_template_namespace_id,
        /// retrieval_procedure_template_id) REFERENCES
        /// retrieval_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn retrieval_procedure_template_key(
            &self,
        ) -> ::aps_resources::RetrievalProcedureTemplateKey {
            ::aps_resources::RetrievalProcedureTemplateKey {
                namespace_id: self.retrieval_procedure_template_namespace_id,
                id: self.retrieval_procedure_template_id,
            }
        }
    }
    /// The primary key of a row of `retrieval_procedures`.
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
    pub struct RetrievalProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `retrieval_procedures` row from one key on its
    /// builder.
    pub trait SetRetrievalProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: RetrievalProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: RetrievalProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetRetrievalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = retrieval_procedures::table>
            + ::diesel_builders::SetColumn<retrieval_procedures::namespace_id>
            + ::diesel_builders::SetColumn<retrieval_procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: RetrievalProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<retrieval_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<retrieval_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::procedures::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `retrieval_procedures` row from one
    /// key on its builder.
    pub trait TrySetRetrievalProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: RetrievalProcedureKey,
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
            key: RetrievalProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetRetrievalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = retrieval_procedures::table>
            + ::diesel_builders::TrySetColumn<retrieval_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<retrieval_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<retrieval_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<retrieval_procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedures::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::procedures::id>>::Error>,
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
            key: RetrievalProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<retrieval_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<retrieval_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::procedures::id>::try_set_column(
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
    impl From<RetrievalProcedureKey> for ::aps_resources::ProcedureKey {
        #[inline]
        fn from(key: RetrievalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<RetrievalProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: RetrievalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<RetrievalProcedureKey>
        for (retrieval_procedures::namespace_id, retrieval_procedures::id)
    {
        type Output = <(
            retrieval_procedures::namespace_id,
            retrieval_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: RetrievalProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `retrieval_procedure_template_namespace_id,
    /// retrieval_procedure_template_id` columns of a `retrieval_procedures` row
    /// from one key on its builder.
    pub trait SetRetrievalProcedureRetrievalProcedureTemplateKey: Sized {
        /// Sets `retrieval_procedure_template_namespace_id`,
        /// `retrieval_procedure_template_id` from `key`.
        fn retrieval_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::RetrievalProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `retrieval_procedure_template_namespace_id`,
        /// `retrieval_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn retrieval_procedure_template_key(
            mut self,
            key: ::aps_resources::RetrievalProcedureTemplateKey,
        ) -> Self {
            self.retrieval_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetRetrievalProcedureRetrievalProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                retrieval_procedures::retrieval_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<retrieval_procedures::retrieval_procedure_template_id>,
    {
        #[inline]
        fn retrieval_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::RetrievalProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                retrieval_procedures::retrieval_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                retrieval_procedures::retrieval_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `retrieval_procedure_template_namespace_id,
    /// retrieval_procedure_template_id` columns of a `retrieval_procedures` row
    /// from one key on its builder.
    pub trait TrySetRetrievalProcedureRetrievalProcedureTemplateKey: Sized {
        /// Checks and sets `retrieval_procedure_template_namespace_id`,
        /// `retrieval_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_retrieval_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::RetrievalProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `retrieval_procedure_template_namespace_id`,
        /// `retrieval_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_retrieval_procedure_template_key(
            mut self,
            key: ::aps_resources::RetrievalProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_retrieval_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetRetrievalProcedureRetrievalProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                retrieval_procedures::retrieval_procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<retrieval_procedures::retrieval_procedure_template_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                retrieval_procedures::retrieval_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                retrieval_procedures::retrieval_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_retrieval_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::RetrievalProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                retrieval_procedures::retrieval_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                retrieval_procedures::retrieval_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for retrieval_procedures::table {
        type ProcedureTemplateTable = aps_resources::retrieval_procedure_templates::table;
    }
    /// Shape of `retrieval_procedures` the procedure runner renders.
    pub const RETRIEVAL_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "retrieval_procedures",
            template_table_name: "retrieval_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedures,
        ::aps_resources::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedures,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedures,
        ::aps_resources::retrieval_procedure_templates
    );
}
pub use retrieval_procedures_model::*;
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
    #[table_model(foreign_key((child_role_id), (::aps_resources::slot_roles::id)))]
    #[table_model(foreign_key((parent_role_id), (::aps_resources::slot_roles::id)))]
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
    ::diesel::allow_tables_to_appear_in_same_query!(slot_role_pairs, ::aps_resources::slot_roles);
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
pub mod storage_procedure_templates_model {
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
    /// Typed slots and parameters for storage.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedure_templates))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (stored_into_model_namespace_id, stored_into_model_id),
            (
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (stored_asset_model_namespace_id, stored_asset_model_id),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stored_into_slot_namespace_id,
                stored_into_slot_id,
                namespace_id,
                id,
                stored_into_model_namespace_id,
                stored_into_model_id,
                stored_into_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stored_asset_slot_namespace_id,
                stored_asset_slot_id,
                namespace_id,
                id,
                stored_asset_model_namespace_id,
                stored_asset_model_id,
                stored_asset_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stored_asset_slot_namespace_id,
                stored_asset_slot_id,
                namespace_id,
                id,
                stored_into_slot_namespace_id,
                stored_into_slot_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::placed_into_slot_namespace_id,
                ::aps_resources::procedure_template_slots::placed_into_slot_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stored_into_model_namespace_id,
                stored_into_model_id,
                stored_into_model_archived
            ),
            (
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id,
                ::aps_resources::container_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                stored_asset_model_namespace_id,
                stored_asset_model_id,
                stored_asset_model_archived
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = storage_procedure_templates)]
    pub struct StorageProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stored_into_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_into_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `stored_into` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_into_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stored_into_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_into_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `stored_into` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_into_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `stored_into` slot.
        #[table_model(generated)]
        stored_into_slot_role_id: String,
        /// Namespace of `stored_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_asset_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `stored_asset` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_asset_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `stored_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `stored_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        stored_asset_model_id: ::rosetta_uuid::Uuid,
        /// Required role of the `stored_asset` slot.
        #[table_model(generated)]
        stored_asset_slot_role_id: String,
        /// Target temperature in kelvin.
        #[table_model(database_default)]
        temperature_k: f64,
        /// Allowed temperature deviation as a percentage of the target.
        #[table_model(database_default)]
        temperature_tolerance_percentage: f64,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `stored_into_model_id`.
        #[table_model(database_default)]
        #[infallible]
        stored_into_model_archived: bool,
        /// Archive state of the row named by `stored_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        stored_asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        storage_procedure_templates::namespace_id,
        storage_procedure_templates::id,
        storage_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateColumn<storage_procedure_templates::temperature_k>
        for <storage_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::storage_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::storage_procedure_templates::temperature_k::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::storage_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::storage_procedure_templates::temperature_k::NAME],
                        "temperature_k < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::ValidateColumn<
            storage_procedure_templates::temperature_tolerance_percentage,
        > for <storage_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_tolerance_percentage: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*temperature_tolerance_percentage)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::storage_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::storage_procedure_templates::temperature_tolerance_percentage::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_tolerance_percentage)
                > ::sql_values::postgres::PgFloat8::from(100f64)
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than_value(
                        <crate::storage_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::storage_procedure_templates::temperature_tolerance_percentage::NAME,
                        100f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::namespace_id>
        for StorageProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedure_templates::id>
        for StorageProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for StorageProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for StorageProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl StorageProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> StorageProcedureTemplateKey {
            StorageProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `container_models` row that foreign key
        /// `storage_procedure_templates (stored_into_model_namespace_id,
        /// stored_into_model_id) REFERENCES container_models (namespace_id,
        /// id)` references.
        #[inline]
        #[must_use]
        pub fn stored_into_model_key(&self) -> ::aps_resources::ContainerModelKey {
            ::aps_resources::ContainerModelKey {
                namespace_id: self.stored_into_model_namespace_id,
                id: self.stored_into_model_id,
            }
        }
        /// Returns the key of the `physical_asset_models` row that foreign key
        /// `storage_procedure_templates (stored_asset_model_namespace_id,
        /// stored_asset_model_id) REFERENCES physical_asset_models
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn stored_asset_model_key(&self) -> ::aps_resources::PhysicalAssetModelKey {
            ::aps_resources::PhysicalAssetModelKey {
                namespace_id: self.stored_asset_model_namespace_id,
                id: self.stored_asset_model_id,
            }
        }
    }
    /// The primary key of a row of `storage_procedure_templates`.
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
    pub struct StorageProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `storage_procedure_templates` row from one key
    /// on its builder.
    pub trait SetStorageProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: StorageProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: StorageProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetStorageProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = storage_procedure_templates::table>
            + ::diesel_builders::SetColumn<storage_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<storage_procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: StorageProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<storage_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<storage_procedure_templates::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::procedure_templates::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `storage_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetStorageProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: StorageProcedureTemplateKey,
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
            key: StorageProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetStorageProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = storage_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<storage_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<storage_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    storage_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<storage_procedure_templates::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedure_templates::id,
                >>::Error,
            >,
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
            key: StorageProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                storage_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<storage_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<StorageProcedureTemplateKey> for ::aps_resources::ProcedureTemplateKey {
        #[inline]
        fn from(key: StorageProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<StorageProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: StorageProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<StorageProcedureTemplateKey>
        for (storage_procedure_templates::namespace_id, storage_procedure_templates::id)
    {
        type Output = <(
            storage_procedure_templates::namespace_id,
            storage_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: StorageProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `stored_into_model_namespace_id, stored_into_model_id` columns
    /// of a `storage_procedure_templates` row from one key on its builder.
    pub trait SetStorageProcedureTemplateStoredIntoModelKey: Sized {
        /// Sets `stored_into_model_namespace_id`, `stored_into_model_id` from
        /// `key`.
        fn stored_into_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> &mut Self;
        /// Sets `stored_into_model_namespace_id`, `stored_into_model_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn stored_into_model_key(mut self, key: ::aps_resources::ContainerModelKey) -> Self {
            self.stored_into_model_key_ref(key);
            self
        }
    }
    impl<T> SetStorageProcedureTemplateStoredIntoModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                storage_procedure_templates::stored_into_model_namespace_id,
            > + ::diesel_builders::SetColumn<storage_procedure_templates::stored_into_model_id>,
    {
        #[inline]
        fn stored_into_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                storage_procedure_templates::stored_into_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                storage_procedure_templates::stored_into_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `stored_into_model_namespace_id,
    /// stored_into_model_id` columns of a `storage_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetStorageProcedureTemplateStoredIntoModelKey: Sized {
        /// Checks and sets `stored_into_model_namespace_id`,
        /// `stored_into_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_stored_into_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `stored_into_model_namespace_id`,
        /// `stored_into_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_stored_into_model_key(
            mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_stored_into_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetStorageProcedureTemplateStoredIntoModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                storage_procedure_templates::stored_into_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<storage_procedure_templates::stored_into_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                storage_procedure_templates::stored_into_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                storage_procedure_templates::stored_into_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_stored_into_model_key_ref(
            &mut self,
            key: ::aps_resources::ContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                storage_procedure_templates::stored_into_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                storage_procedure_templates::stored_into_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `stored_asset_model_namespace_id, stored_asset_model_id`
    /// columns of a `storage_procedure_templates` row from one key on its
    /// builder.
    pub trait SetStorageProcedureTemplateStoredAssetModelKey: Sized {
        /// Sets `stored_asset_model_namespace_id`, `stored_asset_model_id` from
        /// `key`.
        fn stored_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> &mut Self;
        /// Sets `stored_asset_model_namespace_id`, `stored_asset_model_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn stored_asset_model_key(mut self, key: ::aps_resources::PhysicalAssetModelKey) -> Self {
            self.stored_asset_model_key_ref(key);
            self
        }
    }
    impl<T> SetStorageProcedureTemplateStoredAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                storage_procedure_templates::stored_asset_model_namespace_id,
            > + ::diesel_builders::SetColumn<storage_procedure_templates::stored_asset_model_id>,
    {
        #[inline]
        fn stored_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                storage_procedure_templates::stored_asset_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                storage_procedure_templates::stored_asset_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `stored_asset_model_namespace_id,
    /// stored_asset_model_id` columns of a `storage_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetStorageProcedureTemplateStoredAssetModelKey: Sized {
        /// Checks and sets `stored_asset_model_namespace_id`,
        /// `stored_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_stored_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `stored_asset_model_namespace_id`,
        /// `stored_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_stored_asset_model_key(
            mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_stored_asset_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetStorageProcedureTemplateStoredAssetModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                storage_procedure_templates::stored_asset_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<storage_procedure_templates::stored_asset_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                storage_procedure_templates::stored_asset_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                storage_procedure_templates::stored_asset_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_stored_asset_model_key_ref(
            &mut self,
            key: ::aps_resources::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                storage_procedure_templates::stored_asset_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                storage_procedure_templates::stored_asset_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Shape of `storage_procedure_templates` the procedure runner renders.
    pub const STORAGE_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "storage_procedure_templates",
            setpoints: &[
                procedure_like::shape::ColumnShape {
                    name: "temperature_k",
                    label: Some("Target temperature in kelvin."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Kelvin),
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "temperature_tolerance_percentage",
                    label: Some("Allowed temperature deviation as a percentage of the target."),
                    sql_type: procedure_like::shape::SqlType::DoublePrecision,
                    unit: Some(procedure_like::shape::Unit::Percentage),
                    required: true,
                },
            ],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "stored_into",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "container_models",
                    slot_column: "stored_into_slot_id",
                    model_column: "stored_into_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "stored_asset",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "physical_asset_models",
                    slot_column: "stored_asset_slot_id",
                    model_column: "stored_asset_model_id",
                    placed_into: Some("stored_into"),
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedure_templates,
        ::aps_resources::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedure_templates,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedure_templates,
        ::aps_resources::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedure_templates,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedure_templates,
        ::aps_resources::resources
    );
}
pub use storage_procedure_templates_model::*;
pub mod storage_procedures_model {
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
    /// Recorded execution of a storage template.
    #[table_model(ancestors(aps_resources::resources, aps_resources::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::procedures::namespace_id, ::aps_resources::procedures::id)
        )
    )]
    #[table_model(
        foreign_key(
            (storage_procedure_template_namespace_id, storage_procedure_template_id),
            (
                ::aps_resources::storage_procedure_templates::namespace_id,
                ::aps_resources::storage_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                storage_procedure_template_namespace_id,
                storage_procedure_template_id,
                storage_procedure_template_archived
            ),
            (
                ::aps_resources::storage_procedure_templates::namespace_id,
                ::aps_resources::storage_procedure_templates::id,
                ::aps_resources::storage_procedure_templates::archived
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = storage_procedures)]
    pub struct StorageProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_resources::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `storage_procedure_template_id`.
        #[same_as(aps_resources::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        storage_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_resources::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        storage_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_resources::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Measured temperature k.
        temperature_k: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `storage_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        storage_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<storage_procedures::temperature_k>
        for <storage_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(temperature_k: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::storage_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::storage_procedures::temperature_k::NAME,
                    0f64,
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*temperature_k)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::storage_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::storage_procedures::temperature_k::NAME],
                    "temperature_k < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<storage_procedures::table>
        for <storage_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(temperature_k)) = (
                <Self as diesel_builders::MayGetColumn<
                    storage_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    storage_procedures::temperature_k,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*temperature_k).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::storage_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::storage_procedures::status_id::NAME,
                            crate::storage_procedures::temperature_k::NAME,
                        ],
                        "status_id <> 'completed' OR temperature_k IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::namespace_id> for StorageProcedure {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::procedures::id> for StorageProcedure {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for StorageProcedure {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for StorageProcedure {
        fn get_column_ref(
            &self,
        ) -> &<storage_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl StorageProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> StorageProcedureKey {
            StorageProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `storage_procedure_templates` row that
        /// foreign key `storage_procedures
        /// (storage_procedure_template_namespace_id,
        /// storage_procedure_template_id) REFERENCES
        /// storage_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn storage_procedure_template_key(
            &self,
        ) -> ::aps_resources::StorageProcedureTemplateKey {
            ::aps_resources::StorageProcedureTemplateKey {
                namespace_id: self.storage_procedure_template_namespace_id,
                id: self.storage_procedure_template_id,
            }
        }
    }
    /// The primary key of a row of `storage_procedures`.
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
    pub struct StorageProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `storage_procedures` row from one key on its
    /// builder.
    pub trait SetStorageProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: StorageProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: StorageProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetStorageProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = storage_procedures::table>
            + ::diesel_builders::SetColumn<storage_procedures::namespace_id>
            + ::diesel_builders::SetColumn<storage_procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: StorageProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<storage_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<storage_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::procedures::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `storage_procedures` row from one
    /// key on its builder.
    pub trait TrySetStorageProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: StorageProcedureKey,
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
            key: StorageProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetStorageProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = storage_procedures::table>
            + ::diesel_builders::TrySetColumn<storage_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<storage_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<storage_procedures::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<storage_procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::procedures::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::procedures::id>>::Error>,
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
            key: StorageProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<storage_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<storage_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::procedures::id>::try_set_column(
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
    impl From<StorageProcedureKey> for ::aps_resources::ProcedureKey {
        #[inline]
        fn from(key: StorageProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<StorageProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: StorageProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<StorageProcedureKey>
        for (storage_procedures::namespace_id, storage_procedures::id)
    {
        type Output = <(
            storage_procedures::namespace_id,
            storage_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: StorageProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `storage_procedure_template_namespace_id,
    /// storage_procedure_template_id` columns of a `storage_procedures` row
    /// from one key on its builder.
    pub trait SetStorageProcedureStorageProcedureTemplateKey: Sized {
        /// Sets `storage_procedure_template_namespace_id`,
        /// `storage_procedure_template_id` from `key`.
        fn storage_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::StorageProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `storage_procedure_template_namespace_id`,
        /// `storage_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn storage_procedure_template_key(
            mut self,
            key: ::aps_resources::StorageProcedureTemplateKey,
        ) -> Self {
            self.storage_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetStorageProcedureStorageProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                storage_procedures::storage_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<storage_procedures::storage_procedure_template_id>,
    {
        #[inline]
        fn storage_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::StorageProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                storage_procedures::storage_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                storage_procedures::storage_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `storage_procedure_template_namespace_id,
    /// storage_procedure_template_id` columns of a `storage_procedures` row
    /// from one key on its builder.
    pub trait TrySetStorageProcedureStorageProcedureTemplateKey: Sized {
        /// Checks and sets `storage_procedure_template_namespace_id`,
        /// `storage_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_storage_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::StorageProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `storage_procedure_template_namespace_id`,
        /// `storage_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_storage_procedure_template_key(
            mut self,
            key: ::aps_resources::StorageProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_storage_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetStorageProcedureStorageProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                storage_procedures::storage_procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<storage_procedures::storage_procedure_template_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                storage_procedures::storage_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                storage_procedures::storage_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_storage_procedure_template_key_ref(
            &mut self,
            key: ::aps_resources::StorageProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                storage_procedures::storage_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                storage_procedures::storage_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for storage_procedures::table {
        type ProcedureTemplateTable = aps_resources::storage_procedure_templates::table;
    }
    /// Shape of `storage_procedures` the procedure runner renders.
    pub const STORAGE_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "storage_procedures",
            template_table_name: "storage_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "temperature_k",
                label: Some("Measured temperature k."),
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kelvin),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedures,
        ::aps_resources::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(storage_procedures, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(
        storage_procedures,
        ::aps_resources::storage_procedure_templates
    );
}
pub use storage_procedures_model::*;
pub mod table_name_admitted_parents_model {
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
    /// Tables whose rows a model of another table may name as its parent model
    /// without extending them, such as the product a lot model belongs to. A
    /// model's parent sits on the model's table, a table it extends, or an
    /// admitted parent table of one of those or a table extending it. Each
    /// slice seeds the rows of the tables it creates.
    #[diesel(primary_key(table_name_id, parent_table_name_id))]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key((parent_table_name_id), (::aps_resources::table_names::id))
    )]
    #[diesel(table_name = table_name_admitted_parents)]
    pub struct TableNameAdmittedParent {
        /// Table of the model naming the parent.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Table the parent model may sit on.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        parent_table_name_id: ::aps_public_table_kind::TableKind,
    }
    impl TableNameAdmittedParent {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> TableNameAdmittedParentKey {
            TableNameAdmittedParentKey {
                table_name_id: self.table_name_id,
                parent_table_name_id: self.parent_table_name_id,
            }
        }
    }
    /// The primary key of a row of `table_name_admitted_parents`.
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
    pub struct TableNameAdmittedParentKey {
        /// The `table_name_id` column of the key.
        pub table_name_id: ::aps_public_table_kind::TableKind,
        /// The `parent_table_name_id` column of the key.
        pub parent_table_name_id: ::aps_public_table_kind::TableKind,
    }
    /// Sets the primary key of a `table_name_admitted_parents` row from one key
    /// on its builder.
    pub trait SetTableNameAdmittedParentKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: TableNameAdmittedParentKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: TableNameAdmittedParentKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetTableNameAdmittedParentKey for T
    where
        T: ::diesel::associations::HasTable<Table = table_name_admitted_parents::table>
            + ::diesel_builders::SetColumn<table_name_admitted_parents::table_name_id>
            + ::diesel_builders::SetColumn<table_name_admitted_parents::parent_table_name_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: TableNameAdmittedParentKey) -> &mut Self {
            ::diesel_builders::SetColumn::<table_name_admitted_parents::table_name_id>::set_column(
                self,
                key.table_name_id,
            );
            ::diesel_builders::SetColumn::<
                table_name_admitted_parents::parent_table_name_id,
            >::set_column(self, key.parent_table_name_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<TableNameAdmittedParentKey>
        for (
            table_name_admitted_parents::table_name_id,
            table_name_admitted_parents::parent_table_name_id,
        )
    {
        type Output = <(
            table_name_admitted_parents::table_name_id,
            table_name_admitted_parents::parent_table_name_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::aps_public_table_kind::TableKind,
            ::aps_public_table_kind::TableKind,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: TableNameAdmittedParentKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.table_name_id, key.parent_table_name_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        table_name_admitted_parents,
        ::aps_resources::table_names
    );
}
pub use table_name_admitted_parents_model::*;
pub mod table_name_ancestors_model {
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
    /// Reflexive transitive closure of the APS table tree, one row for a table
    /// and every table it extends, so a row of a subtype table can be checked
    /// against the `table_name_id` of its root row. Each slice seeds the rows
    /// of the tables it creates.
    #[diesel(primary_key(descendant_table_name_id, ancestor_table_name_id))]
    #[table_model(
        foreign_key((descendant_table_name_id), (::aps_resources::table_names::id))
    )]
    #[table_model(
        foreign_key((ancestor_table_name_id), (::aps_resources::table_names::id))
    )]
    #[diesel(table_name = table_name_ancestors)]
    pub struct TableNameAncestor {
        /// Table whose ancestors the row lists.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        descendant_table_name_id: ::aps_public_table_kind::TableKind,
        /// Table the descendant extends, or the descendant itself.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        ancestor_table_name_id: ::aps_public_table_kind::TableKind,
    }
    impl TableNameAncestor {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> TableNameAncestorKey {
            TableNameAncestorKey {
                descendant_table_name_id: self.descendant_table_name_id,
                ancestor_table_name_id: self.ancestor_table_name_id,
            }
        }
    }
    /// The primary key of a row of `table_name_ancestors`.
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
    pub struct TableNameAncestorKey {
        /// The `descendant_table_name_id` column of the key.
        pub descendant_table_name_id: ::aps_public_table_kind::TableKind,
        /// The `ancestor_table_name_id` column of the key.
        pub ancestor_table_name_id: ::aps_public_table_kind::TableKind,
    }
    /// Sets the primary key of a `table_name_ancestors` row from one key on its
    /// builder.
    pub trait SetTableNameAncestorKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: TableNameAncestorKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: TableNameAncestorKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetTableNameAncestorKey for T
    where
        T: ::diesel::associations::HasTable<Table = table_name_ancestors::table>
            + ::diesel_builders::SetColumn<table_name_ancestors::descendant_table_name_id>
            + ::diesel_builders::SetColumn<table_name_ancestors::ancestor_table_name_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: TableNameAncestorKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                table_name_ancestors::descendant_table_name_id,
            >::set_column(self, key.descendant_table_name_id);
            ::diesel_builders::SetColumn::<
                table_name_ancestors::ancestor_table_name_id,
            >::set_column(self, key.ancestor_table_name_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<TableNameAncestorKey>
        for (
            table_name_ancestors::descendant_table_name_id,
            table_name_ancestors::ancestor_table_name_id,
        )
    {
        type Output = <(
            table_name_ancestors::descendant_table_name_id,
            table_name_ancestors::ancestor_table_name_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::aps_public_table_kind::TableKind,
            ::aps_public_table_kind::TableKind,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: TableNameAncestorKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.descendant_table_name_id, key.ancestor_table_name_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        table_name_ancestors,
        ::aps_resources::table_names
    );
}
pub use table_name_ancestors_model::*;
pub mod table_names_model {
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
    /// Registry of APS tables, named by the `table_name_id` column of every
    /// root row so a client can resolve the most concrete table holding a
    /// `resource`.
    #[table_model(foreign_key((instance_table_name_id), (table_names::id)))]
    #[diesel(table_name = table_names)]
    pub struct TableName {
        /// Name of the APS table.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        id: ::aps_public_table_kind::TableKind,
        /// Table holding the instances of an asset model or procedure template
        /// table's rows, the asset table whose model column references the
        /// model table or the procedure table of a procedure template table.
        /// NULL for every other table. The slice creating the instance table
        /// seeds it.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        instance_table_name_id: Option<::aps_public_table_kind::TableKind>,
    }
}
pub use table_names_model::*;
pub mod user_grants_model {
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
    #[diesel(belongs_to(aps_organizations::User, foreign_key = user_id))]
    #[diesel(primary_key(resource_namespace_id, resource_id, user_id))]
    #[table_model(foreign_key((user_id), (::aps_organizations::users::id)))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                resource_namespace_id,
                resource_id,
                resource_archived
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
    #[diesel(table_name = user_grants)]
    pub struct UserGrant {
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: ::rosetta_uuid::Uuid,
        #[diesel(sql_type = ::aps_authz_role::sql_types::Role)]
        role: ::aps_authz_role::Role,
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: Option<::rosetta_utc::TimestampUTC>,
        #[table_model(generated)]
        resource_archived: bool,
    }
    impl UserGrant {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> UserGrantKey {
            UserGrantKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                user_id: self.user_id,
            }
        }
    }
    /// The primary key of a row of `user_grants`.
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
    pub struct UserGrantKey {
        /// The `resource_namespace_id` column of the key.
        pub resource_namespace_id: ::rosetta_uuid::Uuid,
        /// The `resource_id` column of the key.
        pub resource_id: ::rosetta_uuid::Uuid,
        /// The `user_id` column of the key.
        pub user_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `user_grants` row from one key on its builder.
    pub trait SetUserGrantKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: UserGrantKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: UserGrantKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetUserGrantKey for T
    where
        T: ::diesel::associations::HasTable<Table = user_grants::table>
            + ::diesel_builders::SetColumn<user_grants::resource_namespace_id>
            + ::diesel_builders::SetColumn<user_grants::resource_id>
            + ::diesel_builders::SetColumn<user_grants::user_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: UserGrantKey) -> &mut Self {
            ::diesel_builders::SetColumn::<user_grants::resource_namespace_id>::set_column(
                self,
                key.resource_namespace_id,
            );
            ::diesel_builders::SetColumn::<user_grants::resource_id>::set_column(
                self,
                key.resource_id,
            );
            ::diesel_builders::SetColumn::<user_grants::user_id>::set_column(self, key.user_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<UserGrantKey>
        for (user_grants::resource_namespace_id, user_grants::resource_id, user_grants::user_id)
    {
        type Output = <(
            user_grants::resource_namespace_id,
            user_grants::resource_id,
            user_grants::user_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: UserGrantKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.resource_namespace_id, key.resource_id, key.user_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(user_grants, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(user_grants, ::aps_organizations::users);
}
pub use user_grants_model::*;
pub mod volumetric_container_models_model {
    #[derive(
        Copy,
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
    /// Specialization of container models with known maximum volume.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_resources::container_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = volumetric_container_models)]
    pub struct VolumetricContainerModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from `container_models`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::container_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::container_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Maximum internal volume.
        volume_l: f64,
        /// Whether a transfer template or a run relies on the volume, which
        /// then stays as it is.
        #[table_model(database_default)]
        #[infallible]
        in_use: bool,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::container_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        volumetric_container_models::namespace_id,
        volumetric_container_models::id,
        volumetric_container_models::archived
    );
    impl ::diesel_builders::ValidateColumn<volumetric_container_models::volume_l>
        for <volumetric_container_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::volumetric_container_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::volumetric_container_models::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::volumetric_container_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::volumetric_container_models::volume_l::NAME],
                        "volume_l < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for VolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for VolumetricContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::container_models::namespace_id>
        for VolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::container_models::id>
        for VolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for VolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for VolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for VolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for VolumetricContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl VolumetricContainerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> VolumetricContainerModelKey {
            VolumetricContainerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `volumetric_container_models`.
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
    pub struct VolumetricContainerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `volumetric_container_models` row from one key
    /// on its builder.
    pub trait SetVolumetricContainerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: VolumetricContainerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: VolumetricContainerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetVolumetricContainerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = volumetric_container_models::table>
            + ::diesel_builders::SetColumn<volumetric_container_models::namespace_id>
            + ::diesel_builders::SetColumn<volumetric_container_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::container_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::container_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: VolumetricContainerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<volumetric_container_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<volumetric_container_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::container_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::container_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `volumetric_container_models` row
    /// from one key on its builder.
    pub trait TrySetVolumetricContainerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: VolumetricContainerModelKey,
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
            key: VolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetVolumetricContainerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = volumetric_container_models::table>
            + ::diesel_builders::TrySetColumn<volumetric_container_models::namespace_id>
            + ::diesel_builders::TrySetColumn<volumetric_container_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::container_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::container_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    volumetric_container_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<volumetric_container_models::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::asset_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::asset_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::container_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::container_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
                >>::Error,
            >,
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
            key: VolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                volumetric_container_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<volumetric_container_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::container_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::container_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<VolumetricContainerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: VolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumetricContainerModelKey> for ::aps_resources::ContainerModelKey {
        #[inline]
        fn from(key: VolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumetricContainerModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: VolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumetricContainerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: VolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<VolumetricContainerModelKey>
        for (volumetric_container_models::namespace_id, volumetric_container_models::id)
    {
        type Output = <(
            volumetric_container_models::namespace_id,
            volumetric_container_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: VolumetricContainerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `volumetric_container_models` the procedure runner renders.
    pub const VOLUMETRIC_CONTAINER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "volumetric_container_models",
            asset_table_name: "volumetric_containers",
            model_column: "volumetric_container_model_id",
            required: &[
                procedure_like::shape::ColumnShape {
                    name: "organization_namespace_id",
                    label: Some("Namespace of `organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: Some("Organization containing this resource."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volumetric_container_model_namespace_id",
                    label: Some("Namespace of `volumetric_container_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volumetric_container_model_id",
                    label: Some("Volumetric model instantiated by this container."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_container_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_container_models,
        ::aps_resources::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_container_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_container_models,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_container_models,
        ::aps_resources::weighed_container_models
    );
}
pub use volumetric_container_models_model::*;
pub mod weighed_container_models_model {
    #[derive(
        Copy,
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
    /// Specialization of container models with known empty mass.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_resources::container_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = weighed_container_models)]
    pub struct WeighedContainerModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from `container_models`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::container_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::container_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Empty container mass.
        mass_kg: f64,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::container_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<weighed_container_models::mass_kg>
        for <weighed_container_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(mass_kg: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::weighed_container_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::weighed_container_models::mass_kg::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::weighed_container_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::weighed_container_models::mass_kg::NAME],
                        "mass_kg < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for WeighedContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for WeighedContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::container_models::namespace_id>
        for WeighedContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::container_models::id> for WeighedContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for WeighedContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for WeighedContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for WeighedContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for WeighedContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl WeighedContainerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> WeighedContainerModelKey {
            WeighedContainerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `weighed_container_models`.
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
    pub struct WeighedContainerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `weighed_container_models` row from one key on
    /// its builder.
    pub trait SetWeighedContainerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: WeighedContainerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: WeighedContainerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetWeighedContainerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighed_container_models::table>
            + ::diesel_builders::SetColumn<weighed_container_models::namespace_id>
            + ::diesel_builders::SetColumn<weighed_container_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::container_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::container_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: WeighedContainerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<weighed_container_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<weighed_container_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::container_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::container_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `weighed_container_models` row from
    /// one key on its builder.
    pub trait TrySetWeighedContainerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: WeighedContainerModelKey,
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
            key: WeighedContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighedContainerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighed_container_models::table>
            + ::diesel_builders::TrySetColumn<weighed_container_models::namespace_id>
            + ::diesel_builders::TrySetColumn<weighed_container_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::container_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::container_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<weighed_container_models::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<weighed_container_models::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::asset_models::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::asset_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::container_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::container_models::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::physical_asset_models::id,
                >>::Error,
            >,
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
            key: WeighedContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                weighed_container_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<weighed_container_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::container_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::container_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<WeighedContainerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: WeighedContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedContainerModelKey> for ::aps_resources::ContainerModelKey {
        #[inline]
        fn from(key: WeighedContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedContainerModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: WeighedContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedContainerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: WeighedContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<WeighedContainerModelKey>
        for (weighed_container_models::namespace_id, weighed_container_models::id)
    {
        type Output = <(
            weighed_container_models::namespace_id,
            weighed_container_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: WeighedContainerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `weighed_container_models` the procedure runner renders.
    pub const WEIGHED_CONTAINER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "weighed_container_models",
            asset_table_name: "containers",
            model_column: "container_model_id",
            required: &[
                procedure_like::shape::ColumnShape {
                    name: "organization_namespace_id",
                    label: Some("Namespace of `organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: Some("Organization containing this resource."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "container_model_namespace_id",
                    label: Some("Namespace of `container_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "container_model_id",
                    label: Some("Container model instantiated by this physical container."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_container_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_container_models,
        ::aps_resources::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_container_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_container_models,
        ::aps_resources::resources
    );
}
pub use weighed_container_models_model::*;
pub mod weighed_volumetric_container_models_model {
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
    /// Container models with both empty mass and maximum volume.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_resources::physical_asset_models,
        aps_resources::container_models,
        aps_resources::volumetric_container_models,
        aps_resources::weighed_container_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::weighed_container_models::namespace_id,
                ::aps_resources::weighed_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::volumetric_container_models::namespace_id,
                ::aps_resources::volumetric_container_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = weighed_volumetric_container_models)]
    pub struct WeighedVolumetricContainerModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Model shared by the weighed and volumetric subtypes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::volumetric_container_models::organization_namespace_id)]
        #[same_as(aps_resources::weighed_container_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::volumetric_container_models::organization_id)]
        #[same_as(aps_resources::weighed_container_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::volumetric_container_models::archived)]
        #[same_as(aps_resources::weighed_container_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::container_models::namespace_id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::container_models::id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::namespace_id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::physical_asset_models::id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::volumetric_container_models::namespace_id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::volumetric_container_models::id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::weighed_container_models::namespace_id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::weighed_container_models::id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl WeighedVolumetricContainerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> WeighedVolumetricContainerModelKey {
            WeighedVolumetricContainerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `weighed_volumetric_container_models`.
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
    pub struct WeighedVolumetricContainerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `weighed_volumetric_container_models` row from
    /// one key on its builder.
    pub trait SetWeighedVolumetricContainerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: WeighedVolumetricContainerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: WeighedVolumetricContainerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetWeighedVolumetricContainerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighed_volumetric_container_models::table>
            + ::diesel_builders::SetColumn<weighed_volumetric_container_models::namespace_id>
            + ::diesel_builders::SetColumn<weighed_volumetric_container_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::container_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::container_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>
            + ::diesel_builders::SetColumn<::aps_resources::volumetric_container_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::volumetric_container_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::weighed_container_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::weighed_container_models::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: WeighedVolumetricContainerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                weighed_volumetric_container_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<weighed_volumetric_container_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::container_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::container_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::physical_asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_resources::volumetric_container_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::volumetric_container_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::weighed_container_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::weighed_container_models::id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a
    /// `weighed_volumetric_container_models` row from one key on its builder.
    pub trait TrySetWeighedVolumetricContainerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: WeighedVolumetricContainerModelKey,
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
            key: WeighedVolumetricContainerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighedVolumetricContainerModelKey for T
    where
        T: ::diesel::associations::HasTable<
                Table = weighed_volumetric_container_models::table,
            >
            + ::diesel_builders::TrySetColumn<
                weighed_volumetric_container_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<weighed_volumetric_container_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::container_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_resources::container_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<::aps_resources::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::volumetric_container_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::volumetric_container_models::id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::weighed_container_models::namespace_id,
            >
            + ::diesel_builders::TrySetColumn<
                ::aps_resources::weighed_container_models::id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                weighed_volumetric_container_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                weighed_volumetric_container_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::asset_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::container_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::container_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::physical_asset_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::resources::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::volumetric_container_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::volumetric_container_models::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::weighed_container_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::weighed_container_models::id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: WeighedVolumetricContainerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                weighed_volumetric_container_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                weighed_volumetric_container_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::container_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::container_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::physical_asset_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::volumetric_container_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::volumetric_container_models::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::weighed_container_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::weighed_container_models::id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl From<WeighedVolumetricContainerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: WeighedVolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedVolumetricContainerModelKey> for ::aps_resources::ContainerModelKey {
        #[inline]
        fn from(key: WeighedVolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedVolumetricContainerModelKey> for ::aps_resources::PhysicalAssetModelKey {
        #[inline]
        fn from(key: WeighedVolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedVolumetricContainerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: WeighedVolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedVolumetricContainerModelKey> for ::aps_resources::VolumetricContainerModelKey {
        #[inline]
        fn from(key: WeighedVolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedVolumetricContainerModelKey> for ::aps_resources::WeighedContainerModelKey {
        #[inline]
        fn from(key: WeighedVolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<WeighedVolumetricContainerModelKey>
        for (
            weighed_volumetric_container_models::namespace_id,
            weighed_volumetric_container_models::id,
        )
    {
        type Output =
            <(
                weighed_volumetric_container_models::namespace_id,
                weighed_volumetric_container_models::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: WeighedVolumetricContainerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `weighed_volumetric_container_models` the procedure runner
    /// renders.
    pub const WEIGHED_VOLUMETRIC_CONTAINER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "weighed_volumetric_container_models",
            asset_table_name: "volumetric_containers",
            model_column: "volumetric_container_model_id",
            required: &[
                procedure_like::shape::ColumnShape {
                    name: "organization_namespace_id",
                    label: Some("Namespace of `organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: Some("Organization containing this resource."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volumetric_container_model_namespace_id",
                    label: Some("Namespace of `volumetric_container_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volumetric_container_model_id",
                    label: Some("Volumetric model instantiated by this container."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_volumetric_container_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_volumetric_container_models,
        ::aps_resources::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_volumetric_container_models,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_volumetric_container_models,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_volumetric_container_models,
        ::aps_resources::volumetric_container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_volumetric_container_models,
        ::aps_resources::weighed_container_models
    );
}
pub use weighed_volumetric_container_models_model::*;
