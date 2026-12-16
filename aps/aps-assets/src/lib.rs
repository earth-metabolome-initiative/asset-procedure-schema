#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_assets;
pub mod asset_lifecycle_facts_model {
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
    /// Production and consumption facts visible to the asset's readers.
    #[diesel(primary_key(asset_namespace_id, asset_id, produces))]
    #[table_model(
        foreign_key(
            (
                asset_namespace_id,
                asset_id,
                asset_organization_namespace_id,
                asset_organization_id
            ),
            (
                ::aps_assets::assets::namespace_id,
                ::aps_assets::assets::id,
                ::aps_assets::assets::organization_namespace_id,
                ::aps_assets::assets::organization_id
            )
        )
    )]
    #[diesel(table_name = asset_lifecycle_facts)]
    pub struct AssetLifecycleFact {
        /// Namespace of `asset_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Asset produced or consumed.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `asset_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_organization_id: ::rosetta_uuid::Uuid,
        /// `true` for production, `false` for consumption.
        produces: bool,
    }
    impl AssetLifecycleFact {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetLifecycleFactKey {
            AssetLifecycleFactKey {
                asset_namespace_id: self.asset_namespace_id,
                asset_id: self.asset_id,
                produces: self.produces,
            }
        }
    }
    /// The primary key of a row of `asset_lifecycle_facts`.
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
    pub struct AssetLifecycleFactKey {
        /// The `asset_namespace_id` column of the key.
        pub asset_namespace_id: ::rosetta_uuid::Uuid,
        /// The `asset_id` column of the key.
        pub asset_id: ::rosetta_uuid::Uuid,
        /// The `produces` column of the key.
        pub produces: bool,
    }
    /// Sets the primary key of a `asset_lifecycle_facts` row from one key on
    /// its builder.
    pub trait SetAssetLifecycleFactKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetLifecycleFactKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetLifecycleFactKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetLifecycleFactKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_lifecycle_facts::table>
            + ::diesel_builders::SetColumn<asset_lifecycle_facts::asset_namespace_id>
            + ::diesel_builders::SetColumn<asset_lifecycle_facts::asset_id>
            + ::diesel_builders::SetColumn<asset_lifecycle_facts::produces>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetLifecycleFactKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_lifecycle_facts::asset_namespace_id>::set_column(
                self,
                key.asset_namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_lifecycle_facts::asset_id>::set_column(
                self,
                key.asset_id,
            );
            ::diesel_builders::SetColumn::<asset_lifecycle_facts::produces>::set_column(
                self,
                key.produces,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetLifecycleFactKey>
        for (
            asset_lifecycle_facts::asset_namespace_id,
            asset_lifecycle_facts::asset_id,
            asset_lifecycle_facts::produces,
        )
    {
        type Output = <(
            asset_lifecycle_facts::asset_namespace_id,
            asset_lifecycle_facts::asset_id,
            asset_lifecycle_facts::produces,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            bool,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AssetLifecycleFactKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.asset_namespace_id, key.asset_id, key.produces),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_lifecycle_facts, ::aps_assets::assets);
}
pub use asset_lifecycle_facts_model::*;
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
pub mod asset_move_kinds_model {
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
    /// How one bound asset moves relative to another bound in the same
    /// procedure.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = asset_move_kinds)]
    pub struct AssetMoveKind {
        /// Kind name, `into` for a placement, `from` for a retrieval and
        /// `source` for a transfer drawing from a sample in a container.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<asset_move_kinds::id>
        for <asset_move_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::asset_move_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_move_kinds::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::asset_move_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_move_kinds::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use asset_move_kinds_model::*;
pub mod asset_moves_model {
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
    /// One row per pair of bindings in one procedure where the asset of one
    /// goes into the asset of the other, comes from it, or is a transfer's
    /// source sample in it. Trusted triggers rewrite the rows from the
    /// procedure's own bindings, slots and typed row, and keep the procedure's
    /// status and times on them.
    #[diesel(belongs_to(aps_assets::AssetMoveKind, foreign_key = kind_id))]
    #[diesel(belongs_to(aps_assets::ProcedureStatus, foreign_key = status_id))]
    #[diesel(primary_key(
        contained_binding_namespace_id,
        contained_binding_id,
        holder_binding_namespace_id,
        holder_binding_id,
        kind_id
    ))]
    #[table_model(foreign_key((kind_id), (::aps_assets::asset_move_kinds::id)))]
    #[table_model(foreign_key((status_id), (::aps_assets::procedure_statuses::id)))]
    #[table_model(
        foreign_key(
            (asset_namespace_id, asset_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[table_model(
        foreign_key(
            (container_namespace_id, container_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                contained_binding_namespace_id,
                contained_binding_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_assets::procedure_assets::namespace_id,
                ::aps_assets::procedure_assets::id,
                ::aps_assets::procedure_assets::organization_namespace_id,
                ::aps_assets::procedure_assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                holder_binding_namespace_id,
                holder_binding_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_assets::procedure_assets::namespace_id,
                ::aps_assets::procedure_assets::id,
                ::aps_assets::procedure_assets::organization_namespace_id,
                ::aps_assets::procedure_assets::organization_id
            )
        )
    )]
    #[diesel(table_name = asset_moves)]
    pub struct AssetMove {
        /// Namespace of `contained_binding_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the moving asset.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `holder_binding_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the container.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_id: ::rosetta_uuid::Uuid,
        /// How the asset moves.
        kind_id: String,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the procedure.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Procedure binding both assets.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Moving asset.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_namespace_id: ::rosetta_uuid::Uuid,
        /// Container.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_id: ::rosetta_uuid::Uuid,
        /// Status of the procedure.
        status_id: String,
        /// When the procedure started.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        started_at: Option<::rosetta_utc::TimestampUTC>,
        /// When the procedure ended, the time a completed placement's asset
        /// enters its container.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        ended_at: Option<::rosetta_utc::TimestampUTC>,
    }
    impl AssetMove {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetMoveKey {
            AssetMoveKey {
                contained_binding_namespace_id: self.contained_binding_namespace_id,
                contained_binding_id: self.contained_binding_id,
                holder_binding_namespace_id: self.holder_binding_namespace_id,
                holder_binding_id: self.holder_binding_id,
                kind_id: self.kind_id.clone(),
            }
        }
        /// Returns the key of the `assets` row that foreign key `asset_moves
        /// (asset_namespace_id, asset_id) REFERENCES assets (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn asset_key(&self) -> ::aps_assets::AssetKey {
            ::aps_assets::AssetKey { namespace_id: self.asset_namespace_id, id: self.asset_id }
        }
        /// Returns the key of the `assets` row that foreign key `asset_moves
        /// (container_namespace_id, container_id) REFERENCES assets
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn container_key(&self) -> ::aps_assets::AssetKey {
            ::aps_assets::AssetKey {
                namespace_id: self.container_namespace_id,
                id: self.container_id,
            }
        }
    }
    /// The primary key of a row of `asset_moves`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct AssetMoveKey {
        /// The `contained_binding_namespace_id` column of the key.
        pub contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `contained_binding_id` column of the key.
        pub contained_binding_id: ::rosetta_uuid::Uuid,
        /// The `holder_binding_namespace_id` column of the key.
        pub holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `holder_binding_id` column of the key.
        pub holder_binding_id: ::rosetta_uuid::Uuid,
        /// The `kind_id` column of the key.
        pub kind_id: String,
    }
    /// Sets the primary key of a `asset_moves` row from one key on its builder.
    pub trait SetAssetMoveKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetMoveKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetMoveKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetMoveKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_moves::table>
            + ::diesel_builders::SetColumn<asset_moves::contained_binding_namespace_id>
            + ::diesel_builders::SetColumn<asset_moves::contained_binding_id>
            + ::diesel_builders::SetColumn<asset_moves::holder_binding_namespace_id>
            + ::diesel_builders::SetColumn<asset_moves::holder_binding_id>
            + ::diesel_builders::SetColumn<asset_moves::kind_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetMoveKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_moves::contained_binding_namespace_id>::set_column(
                self,
                key.contained_binding_namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::contained_binding_id>::set_column(
                self,
                key.contained_binding_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::holder_binding_namespace_id>::set_column(
                self,
                key.holder_binding_namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::holder_binding_id>::set_column(
                self,
                key.holder_binding_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::kind_id>::set_column(self, key.kind_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetMoveKey>
        for (
            asset_moves::contained_binding_namespace_id,
            asset_moves::contained_binding_id,
            asset_moves::holder_binding_namespace_id,
            asset_moves::holder_binding_id,
            asset_moves::kind_id,
        )
    {
        type Output = <(
            asset_moves::contained_binding_namespace_id,
            asset_moves::contained_binding_id,
            asset_moves::holder_binding_namespace_id,
            asset_moves::holder_binding_id,
            asset_moves::kind_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            String,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AssetMoveKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.contained_binding_namespace_id,
                    key.contained_binding_id,
                    key.holder_binding_namespace_id,
                    key.holder_binding_id,
                    key.kind_id,
                ),
            )
        }
    }
    /// Sets the `asset_namespace_id, asset_id` columns of a `asset_moves` row
    /// from one key on its builder.
    pub trait SetAssetMoveAssetKey: Sized {
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        fn asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_key(mut self, key: ::aps_assets::AssetKey) -> Self {
            self.asset_key_ref(key);
            self
        }
    }
    impl<T> SetAssetMoveAssetKey for T
    where
        T: ::diesel_builders::SetColumn<asset_moves::asset_namespace_id>
            + ::diesel_builders::SetColumn<asset_moves::asset_id>,
    {
        #[inline]
        fn asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_moves::asset_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::asset_id>::set_column(self, key.id);
            self
        }
    }
    /// Sets the `container_namespace_id, container_id` columns of a
    /// `asset_moves` row from one key on its builder.
    pub trait SetAssetMoveContainerKey: Sized {
        /// Sets `container_namespace_id`, `container_id` from `key`.
        fn container_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `container_namespace_id`, `container_id` from `key`.
        #[inline]
        #[must_use]
        fn container_key(mut self, key: ::aps_assets::AssetKey) -> Self {
            self.container_key_ref(key);
            self
        }
    }
    impl<T> SetAssetMoveContainerKey for T
    where
        T: ::diesel_builders::SetColumn<asset_moves::container_namespace_id>
            + ::diesel_builders::SetColumn<asset_moves::container_id>,
    {
        #[inline]
        fn container_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_moves::container_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::container_id>::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_moves, ::aps_assets::asset_move_kinds);
    ::diesel::allow_tables_to_appear_in_same_query!(asset_moves, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(asset_moves, ::aps_assets::procedure_assets);
    ::diesel::allow_tables_to_appear_in_same_query!(asset_moves, ::aps_assets::procedure_statuses);
}
pub use asset_moves_model::*;
pub mod asset_outcome_kinds_model {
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
    /// What happens to an asset flowing through a step once a run of it ended.
    /// `again` runs a repeated step's next iteration, `done` closes the step
    /// for the asset, and `failed` takes the asset out of the parent's flow.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = asset_outcome_kinds)]
    pub struct AssetOutcomeKind {
        /// Outcome name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<asset_outcome_kinds::id>
        for <asset_outcome_kinds::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::asset_outcome_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_outcome_kinds::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::asset_outcome_kinds::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_outcome_kinds::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use asset_outcome_kinds_model::*;
pub mod asset_uses_model {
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
    /// One row per binding naming an asset, kept equal to the binding and its
    /// procedure by trusted triggers, so an asset's readers check its lifetime
    /// without reading the procedures that used it.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                namespace_id,
                id,
                organization_namespace_id,
                organization_id,
                asset_namespace_id,
                asset_id,
                procedure_namespace_id,
                procedure_id,
                status_id
            ),
            (
                ::aps_assets::procedure_assets::namespace_id,
                ::aps_assets::procedure_assets::id,
                ::aps_assets::procedure_assets::organization_namespace_id,
                ::aps_assets::procedure_assets::organization_id,
                ::aps_assets::procedure_assets::asset_namespace_id,
                ::aps_assets::procedure_assets::asset_id,
                ::aps_assets::procedure_assets::procedure_namespace_id,
                ::aps_assets::procedure_assets::procedure_id,
                ::aps_assets::procedure_assets::status_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (asset_namespace_id, asset_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[diesel(table_name = asset_uses)]
    pub struct AssetUse {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Binding naming the asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Asset the binding names.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Procedure binding the asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace and identifier pairs from the root down, each followed by
        /// `/`.
        lineage: String,
        /// Whether the binding produces the asset.
        #[infallible]
        produces: bool,
        /// Whether the binding consumes the asset.
        #[infallible]
        consumes: bool,
        /// Status of the procedure.
        #[infallible]
        status_id: String,
        /// When the procedure started.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        started_at: Option<::rosetta_utc::TimestampUTC>,
        /// When the procedure ended.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        ended_at: Option<::rosetta_utc::TimestampUTC>,
    }
    impl ::diesel_builders::ValidateColumn<asset_uses::lineage>
        for <asset_uses::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(lineage: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if lineage.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::asset_uses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_uses::lineage::NAME,
                ));
            }
            if lineage.chars().count() > 4096usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::asset_uses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_uses::lineage::NAME,
                    4096usize,
                ));
            }
            Ok(())
        }
    }
    impl AssetUse {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetUseKey {
            AssetUseKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `assets` row that foreign key `asset_uses
        /// (asset_namespace_id, asset_id) REFERENCES assets (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn asset_key(&self) -> ::aps_assets::AssetKey {
            ::aps_assets::AssetKey { namespace_id: self.asset_namespace_id, id: self.asset_id }
        }
    }
    /// The primary key of a row of `asset_uses`.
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
    pub struct AssetUseKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_uses` row from one key on its builder.
    pub trait SetAssetUseKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetUseKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetUseKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetUseKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_uses::table>
            + ::diesel_builders::SetColumn<asset_uses::namespace_id>
            + ::diesel_builders::SetColumn<asset_uses::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetUseKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_uses::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_uses::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `asset_uses` row from one key on
    /// its builder.
    pub trait TrySetAssetUseKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AssetUseKey,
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
            key: AssetUseKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetUseKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_uses::table>
            + ::diesel_builders::TrySetColumn<asset_uses::namespace_id>
            + ::diesel_builders::TrySetColumn<asset_uses::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_uses::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_uses::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AssetUseKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_uses::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_uses::id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetUseKey>
        for (asset_uses::namespace_id, asset_uses::id)
    {
        type Output =
            <(asset_uses::namespace_id, asset_uses::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: AssetUseKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `asset_namespace_id, asset_id` columns of a `asset_uses` row
    /// from one key on its builder.
    pub trait SetAssetUseAssetKey: Sized {
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        fn asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_key(mut self, key: ::aps_assets::AssetKey) -> Self {
            self.asset_key_ref(key);
            self
        }
    }
    impl<T> SetAssetUseAssetKey for T
    where
        T: ::diesel_builders::SetColumn<asset_uses::asset_namespace_id>
            + ::diesel_builders::SetColumn<asset_uses::asset_id>,
    {
        #[inline]
        fn asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_uses::asset_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_uses::asset_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `asset_namespace_id, asset_id` columns of a
    /// `asset_uses` row from one key on its builder.
    pub trait TrySetAssetUseAssetKey: Sized {
        /// Checks and sets `asset_namespace_id`, `asset_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_asset_key_ref(
            &mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `asset_namespace_id`, `asset_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_asset_key(
            mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_asset_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetUseAssetKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_uses::asset_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_uses::asset_id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_uses::asset_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_uses::asset_id>>::Error>,
    {
        #[inline]
        fn try_asset_key_ref(
            &mut self,
            key: ::aps_assets::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_uses::asset_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_uses::asset_id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_uses, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(asset_uses, ::aps_assets::procedure_assets);
}
pub use asset_uses_model::*;
pub mod assets_model {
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
    /// Tracked things, each a connetto `resource` of kind `'ownable'` in one
    /// project that instantiates one asset model.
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
    #[table_model(
        foreign_key(
            (
                model_namespace_id,
                model_id,
                model_organization_namespace_id,
                model_organization_id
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
                model_namespace_id,
                model_id,
                model_archived,
                model_organization_namespace_id,
                model_organization_id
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
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = assets)]
    pub struct Asset {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the connetto `resource` of kind `'ownable'` this asset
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
        /// connetto project holding the asset.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Most concrete APS table holding this asset.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model the asset instantiates. Immutable. Deleting a model is refused
        /// while assets of it exist.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_organization_id: ::rosetta_uuid::Uuid,
        /// Name, unique within the project.
        name: String,
        /// Free-text description.
        description: Option<String>,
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
        /// Archive state of the row named by `model_id`.
        #[table_model(database_default)]
        #[infallible]
        model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        assets::namespace_id,
        assets::id,
        assets::organization_namespace_id,
        assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        assets::project_namespace_id,
        assets::project_id,
        assets::name,
        assets::organization_namespace_id,
        assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        assets::namespace_id,
        assets::id,
        assets::model_namespace_id,
        assets::model_id
    );
    ::diesel_builders::prelude::unique_index!(
        assets::namespace_id,
        assets::id,
        assets::model_namespace_id,
        assets::model_id,
        assets::organization_namespace_id,
        assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        assets::namespace_id,
        assets::id,
        assets::archived,
        assets::organization_namespace_id,
        assets::organization_id
    );
    impl ::diesel_builders::ValidateColumn<assets::name>
        for <assets::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::assets::name::NAME,
                ));
            }
            if name.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::assets::name::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<assets::description>
        for <assets::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::assets::description::NAME,
                ));
            }
            if description.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::assets::description::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<assets::kind>
        for <assets::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::assets::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Asset {
        fn get_column_ref(
            &self,
        ) -> &<assets::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Asset {
        fn get_column_ref(&self) -> &<assets::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Asset {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetKey {
            AssetKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `assets`.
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
    pub struct AssetKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `assets` row from one key on its builder.
    pub trait SetAssetKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetKey for T
    where
        T: ::diesel::associations::HasTable<Table = assets::table>
            + ::diesel_builders::SetColumn<assets::namespace_id>
            + ::diesel_builders::SetColumn<assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<assets::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `assets` row from one key on its
    /// builder.
    pub trait TrySetAssetKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(mut self, key: AssetKey) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetKey for T
    where
        T: ::diesel::associations::HasTable<Table = assets::table>
            + ::diesel_builders::TrySetColumn<assets::namespace_id>
            + ::diesel_builders::TrySetColumn<assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<assets::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<assets::id>>::Error>,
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
            key: AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<assets::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<AssetKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: AssetKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetKey> for (assets::namespace_id, assets::id) {
        type Output = <(assets::namespace_id, assets::id) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AssetKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(assets, aps_assets::asset_model_ancestors);
    ::diesel::allow_tables_to_appear_in_same_query!(assets, ::aps_resources::asset_models);
    ::diesel::allow_tables_to_appear_in_same_query!(assets, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(assets, ::aps_resources::table_names);
}
pub use assets_model::*;
pub mod connetto_file_attachments_model {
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
    /// A file attached to an ownable resource, readable by whoever reads the
    /// resource.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(resource_namespace_id, resource_id, file_id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                resource_namespace_id,
                resource_id,
                resource_kind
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
    #[diesel(table_name = connetto_file_attachments)]
    pub struct ConnettoFileAttachment {
        /// Namespace of the organization owning the resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization owning the resource, within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of the resource the file is attached to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource the file is attached to, within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Constant `ownable`, holding attachments to ownable resources.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        resource_kind: ::aps_authz_resource_kind::ResourceKind,
        /// 32-byte content identity of the attached file.
        file_id: Vec<u8>,
        /// User who attached the file, `NULL` when a share link or an
        /// installation attached it.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        attached_by_user_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of the share link the file was attached under.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        attached_by_share_link_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Share link the file was attached under, within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        attached_by_share_link_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of the installation that attached the file.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        attached_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Installation that attached the file, within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        attached_by_installation_id: Option<::rosetta_uuid::Uuid>,
    }
    impl ::diesel_builders::ValidateColumn<connetto_file_attachments::file_id>
        for <connetto_file_attachments::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(file_id: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if file_id.len() != 32usize {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_file_attachments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::connetto_file_attachments::file_id::NAME],
                        "octet_length(file_id) = 32",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<connetto_file_attachments::table>
        for <connetto_file_attachments::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(attached_by_share_link_namespace_id), Some(attached_by_share_link_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_attachments::attached_by_share_link_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_attachments::attached_by_share_link_id,
                >>::may_get_column_ref(self),
            ) && (*attached_by_share_link_namespace_id).is_none()
                != (*attached_by_share_link_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_file_attachments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_file_attachments::attached_by_share_link_namespace_id::NAME,
                            crate::connetto_file_attachments::attached_by_share_link_id::NAME,
                        ],
                        "(attached_by_share_link_namespace_id IS NULL) = (attached_by_share_link_id IS NULL)",
                    ),
                );
            }
            if let (Some(attached_by_installation_namespace_id), Some(attached_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_attachments::attached_by_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_attachments::attached_by_installation_id,
                >>::may_get_column_ref(self),
            ) && (*attached_by_installation_namespace_id).is_none()
                != (*attached_by_installation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_file_attachments::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_file_attachments::attached_by_installation_namespace_id::NAME,
                            crate::connetto_file_attachments::attached_by_installation_id::NAME,
                        ],
                        "(attached_by_installation_namespace_id IS NULL) = (attached_by_installation_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ConnettoFileAttachment {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ConnettoFileAttachmentKey {
            ConnettoFileAttachmentKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                file_id: self.file_id.clone(),
            }
        }
    }
    /// The primary key of a row of `connetto_file_attachments`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ConnettoFileAttachmentKey {
        /// The `resource_namespace_id` column of the key.
        pub resource_namespace_id: ::rosetta_uuid::Uuid,
        /// The `resource_id` column of the key.
        pub resource_id: ::rosetta_uuid::Uuid,
        /// The `file_id` column of the key.
        pub file_id: Vec<u8>,
    }
    /// Sets the primary key of a `connetto_file_attachments` row from one key
    /// on its builder.
    pub trait SetConnettoFileAttachmentKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ConnettoFileAttachmentKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ConnettoFileAttachmentKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetConnettoFileAttachmentKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_file_attachments::table>
            + ::diesel_builders::SetColumn<connetto_file_attachments::resource_namespace_id>
            + ::diesel_builders::SetColumn<connetto_file_attachments::resource_id>
            + ::diesel_builders::SetColumn<connetto_file_attachments::file_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ConnettoFileAttachmentKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                connetto_file_attachments::resource_namespace_id,
            >::set_column(self, key.resource_namespace_id);
            ::diesel_builders::SetColumn::<connetto_file_attachments::resource_id>::set_column(
                self,
                key.resource_id,
            );
            ::diesel_builders::SetColumn::<connetto_file_attachments::file_id>::set_column(
                self,
                key.file_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `connetto_file_attachments` row
    /// from one key on its builder.
    pub trait TrySetConnettoFileAttachmentKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ConnettoFileAttachmentKey,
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
            key: ConnettoFileAttachmentKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetConnettoFileAttachmentKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_file_attachments::table>
            + ::diesel_builders::TrySetColumn<connetto_file_attachments::resource_namespace_id>
            + ::diesel_builders::TrySetColumn<connetto_file_attachments::resource_id>
            + ::diesel_builders::TrySetColumn<connetto_file_attachments::file_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                connetto_file_attachments::resource_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<connetto_file_attachments::resource_id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<connetto_file_attachments::file_id>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ConnettoFileAttachmentKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                connetto_file_attachments::resource_namespace_id,
            >::try_set_column(self, key.resource_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                connetto_file_attachments::resource_id,
            >::try_set_column(self, key.resource_id)?;
            ::diesel_builders::TrySetColumn::<connetto_file_attachments::file_id>::try_set_column(
                self,
                key.file_id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ConnettoFileAttachmentKey>
        for (
            connetto_file_attachments::resource_namespace_id,
            connetto_file_attachments::resource_id,
            connetto_file_attachments::file_id,
        )
    {
        type Output = <(
            connetto_file_attachments::resource_namespace_id,
            connetto_file_attachments::resource_id,
            connetto_file_attachments::file_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            Vec<u8>,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ConnettoFileAttachmentKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.resource_namespace_id, key.resource_id, key.file_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        connetto_file_attachments,
        ::aps_resources::resources
    );
}
pub use connetto_file_attachments_model::*;
pub mod digital_assets_model {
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
    /// Assets that are digital files, each instantiating a digital asset model.
    #[table_model(ancestors(aps_resources::resources, aps_assets::assets))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                digital_asset_model_namespace_id,
                digital_asset_model_id,
                digital_asset_model_organization_namespace_id,
                digital_asset_model_organization_id
            ),
            (
                ::aps_resources::digital_asset_models::namespace_id,
                ::aps_resources::digital_asset_models::id,
                ::aps_resources::digital_asset_models::organization_namespace_id,
                ::aps_resources::digital_asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id, file_id),
            (
                ::aps_assets::connetto_file_attachments::resource_namespace_id,
                ::aps_assets::connetto_file_attachments::resource_id,
                ::aps_assets::connetto_file_attachments::file_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = digital_assets)]
    pub struct DigitalAsset {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the asset this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_assets::assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row.
        #[same_as(aps_assets::assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `digital_asset_model_id`.
        #[same_as(aps_assets::assets::model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        digital_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the asset, which must be a digital asset model.
        #[same_as(aps_assets::assets::model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        digital_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `digital_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        digital_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `digital_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        digital_asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Content identity of the file the asset is, attached to the asset
        /// before the asset names it.
        #[infallible]
        file_id: Vec<u8>,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for DigitalAsset {
        fn get_column_ref(
            &self,
        ) -> &<digital_assets::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for DigitalAsset {
        fn get_column_ref(
            &self,
        ) -> &<digital_assets::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for DigitalAsset {
        fn get_column_ref(
            &self,
        ) -> &<digital_assets::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for DigitalAsset {
        fn get_column_ref(
            &self,
        ) -> &<digital_assets::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl DigitalAsset {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DigitalAssetKey {
            DigitalAssetKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `connetto_file_attachments` row that foreign
        /// key `digital_assets (namespace_id, id, file_id) REFERENCES
        /// connetto_file_attachments (resource_namespace_id, resource_id,
        /// file_id)` references.
        #[inline]
        #[must_use]
        pub fn connetto_file_attachment_key(&self) -> ::aps_assets::ConnettoFileAttachmentKey {
            ::aps_assets::ConnettoFileAttachmentKey {
                resource_namespace_id: self.namespace_id,
                resource_id: self.id,
                file_id: self.file_id.clone(),
            }
        }
    }
    /// The primary key of a row of `digital_assets`.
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
    pub struct DigitalAssetKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `digital_assets` row from one key on its
    /// builder.
    pub trait SetDigitalAssetKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DigitalAssetKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DigitalAssetKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDigitalAssetKey for T
    where
        T: ::diesel::associations::HasTable<Table = digital_assets::table>
            + ::diesel_builders::SetColumn<digital_assets::namespace_id>
            + ::diesel_builders::SetColumn<digital_assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DigitalAssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<digital_assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<digital_assets::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::assets::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `digital_assets` row from one key
    /// on its builder.
    pub trait TrySetDigitalAssetKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: DigitalAssetKey,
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
            key: DigitalAssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDigitalAssetKey for T
    where
        T: ::diesel::associations::HasTable<Table = digital_assets::table>
            + ::diesel_builders::TrySetColumn<digital_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<digital_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<digital_assets::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<digital_assets::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::assets::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_assets::assets::id>>::Error>,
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
            key: DigitalAssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<digital_assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<digital_assets::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::id>::try_set_column(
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
    impl From<DigitalAssetKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: DigitalAssetKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<DigitalAssetKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: DigitalAssetKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<DigitalAssetKey>
        for (digital_assets::namespace_id, digital_assets::id)
    {
        type Output = <(
            digital_assets::namespace_id,
            digital_assets::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: DigitalAssetKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `namespace_id, id, file_id` columns of a `digital_assets` row
    /// from one key on its builder.
    pub trait SetDigitalAssetConnettoFileAttachmentKey: Sized {
        /// Sets `namespace_id`, `id`, `file_id` from `key`.
        fn connetto_file_attachment_key_ref(
            &mut self,
            key: ::aps_assets::ConnettoFileAttachmentKey,
        ) -> &mut Self;
        /// Sets `namespace_id`, `id`, `file_id` from `key`.
        #[inline]
        #[must_use]
        fn connetto_file_attachment_key(
            mut self,
            key: ::aps_assets::ConnettoFileAttachmentKey,
        ) -> Self {
            self.connetto_file_attachment_key_ref(key);
            self
        }
    }
    impl<T> SetDigitalAssetConnettoFileAttachmentKey for T
    where
        T: ::diesel_builders::SetColumn<digital_assets::namespace_id>
            + ::diesel_builders::SetColumn<digital_assets::id>
            + ::diesel_builders::SetColumn<digital_assets::file_id>,
    {
        #[inline]
        fn connetto_file_attachment_key_ref(
            &mut self,
            key: ::aps_assets::ConnettoFileAttachmentKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<digital_assets::namespace_id>::set_column(
                self,
                key.resource_namespace_id,
            );
            ::diesel_builders::SetColumn::<digital_assets::id>::set_column(self, key.resource_id);
            ::diesel_builders::SetColumn::<digital_assets::file_id>::set_column(self, key.file_id);
            self
        }
    }
    /// Checks and sets the `namespace_id, id, file_id` columns of a
    /// `digital_assets` row from one key on its builder.
    pub trait TrySetDigitalAssetConnettoFileAttachmentKey: Sized {
        /// Checks and sets `namespace_id`, `id`, `file_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_connetto_file_attachment_key_ref(
            &mut self,
            key: ::aps_assets::ConnettoFileAttachmentKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `namespace_id`, `id`, `file_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_connetto_file_attachment_key(
            mut self,
            key: ::aps_assets::ConnettoFileAttachmentKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_connetto_file_attachment_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDigitalAssetConnettoFileAttachmentKey for T
    where
        T: ::diesel_builders::TrySetColumn<digital_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<digital_assets::id>
            + ::diesel_builders::TrySetColumn<digital_assets::file_id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<digital_assets::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<digital_assets::id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<digital_assets::file_id>>::Error>,
    {
        #[inline]
        fn try_connetto_file_attachment_key_ref(
            &mut self,
            key: ::aps_assets::ConnettoFileAttachmentKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<digital_assets::namespace_id>::try_set_column(
                self,
                key.resource_namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<digital_assets::id>::try_set_column(
                self,
                key.resource_id,
            )?;
            ::diesel_builders::TrySetColumn::<digital_assets::file_id>::try_set_column(
                self,
                key.file_id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(digital_assets, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        digital_assets,
        ::aps_assets::connetto_file_attachments
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        digital_assets,
        ::aps_resources::digital_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(digital_assets, ::aps_resources::resources);
}
pub use digital_assets_model::*;
pub mod move_exits_model {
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
    /// One row per completed placement and later procedure that took its asset
    /// out of the container, by consuming it, placing it elsewhere or
    /// retrieving it. The asset left at the earliest of them. A row outlives
    /// the removal, so an aborted or deleted removal still took the asset out.
    #[diesel(primary_key(
        contained_binding_namespace_id,
        contained_binding_id,
        holder_binding_namespace_id,
        holder_binding_id,
        removal_binding_namespace_id,
        removal_binding_id
    ))]
    #[table_model(
        foreign_key(
            (container_namespace_id, container_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                contained_binding_namespace_id,
                contained_binding_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_assets::procedure_assets::namespace_id,
                ::aps_assets::procedure_assets::id,
                ::aps_assets::procedure_assets::organization_namespace_id,
                ::aps_assets::procedure_assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                holder_binding_namespace_id,
                holder_binding_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_assets::procedure_assets::namespace_id,
                ::aps_assets::procedure_assets::id,
                ::aps_assets::procedure_assets::organization_namespace_id,
                ::aps_assets::procedure_assets::organization_id
            )
        )
    )]
    #[diesel(table_name = move_exits)]
    pub struct MoveExit {
        /// Namespace of `contained_binding_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the placed asset.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `holder_binding_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the container.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `removal_binding_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        removal_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding through which the removal took the asset out.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        removal_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the placement.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_namespace_id: ::rosetta_uuid::Uuid,
        /// Container the asset left.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_id: ::rosetta_uuid::Uuid,
        /// Namespace of `removal_procedure_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        removal_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Procedure that took the asset out.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        removal_procedure_id: ::rosetta_uuid::Uuid,
        /// When the removal started.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        left_at: ::rosetta_utc::TimestampUTC,
    }
    impl MoveExit {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> MoveExitKey {
            MoveExitKey {
                contained_binding_namespace_id: self.contained_binding_namespace_id,
                contained_binding_id: self.contained_binding_id,
                holder_binding_namespace_id: self.holder_binding_namespace_id,
                holder_binding_id: self.holder_binding_id,
                removal_binding_namespace_id: self.removal_binding_namespace_id,
                removal_binding_id: self.removal_binding_id,
            }
        }
        /// Returns the key of the `assets` row that foreign key `move_exits
        /// (container_namespace_id, container_id) REFERENCES assets
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn container_key(&self) -> ::aps_assets::AssetKey {
            ::aps_assets::AssetKey {
                namespace_id: self.container_namespace_id,
                id: self.container_id,
            }
        }
    }
    /// The primary key of a row of `move_exits`.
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
    pub struct MoveExitKey {
        /// The `contained_binding_namespace_id` column of the key.
        pub contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `contained_binding_id` column of the key.
        pub contained_binding_id: ::rosetta_uuid::Uuid,
        /// The `holder_binding_namespace_id` column of the key.
        pub holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `holder_binding_id` column of the key.
        pub holder_binding_id: ::rosetta_uuid::Uuid,
        /// The `removal_binding_namespace_id` column of the key.
        pub removal_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `removal_binding_id` column of the key.
        pub removal_binding_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `move_exits` row from one key on its builder.
    pub trait SetMoveExitKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: MoveExitKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: MoveExitKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetMoveExitKey for T
    where
        T: ::diesel::associations::HasTable<Table = move_exits::table>
            + ::diesel_builders::SetColumn<move_exits::contained_binding_namespace_id>
            + ::diesel_builders::SetColumn<move_exits::contained_binding_id>
            + ::diesel_builders::SetColumn<move_exits::holder_binding_namespace_id>
            + ::diesel_builders::SetColumn<move_exits::holder_binding_id>
            + ::diesel_builders::SetColumn<move_exits::removal_binding_namespace_id>
            + ::diesel_builders::SetColumn<move_exits::removal_binding_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: MoveExitKey) -> &mut Self {
            ::diesel_builders::SetColumn::<move_exits::contained_binding_namespace_id>::set_column(
                self,
                key.contained_binding_namespace_id,
            );
            ::diesel_builders::SetColumn::<move_exits::contained_binding_id>::set_column(
                self,
                key.contained_binding_id,
            );
            ::diesel_builders::SetColumn::<move_exits::holder_binding_namespace_id>::set_column(
                self,
                key.holder_binding_namespace_id,
            );
            ::diesel_builders::SetColumn::<move_exits::holder_binding_id>::set_column(
                self,
                key.holder_binding_id,
            );
            ::diesel_builders::SetColumn::<move_exits::removal_binding_namespace_id>::set_column(
                self,
                key.removal_binding_namespace_id,
            );
            ::diesel_builders::SetColumn::<move_exits::removal_binding_id>::set_column(
                self,
                key.removal_binding_id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<MoveExitKey>
        for (
            move_exits::contained_binding_namespace_id,
            move_exits::contained_binding_id,
            move_exits::holder_binding_namespace_id,
            move_exits::holder_binding_id,
            move_exits::removal_binding_namespace_id,
            move_exits::removal_binding_id,
        )
    {
        type Output = <(
            move_exits::contained_binding_namespace_id,
            move_exits::contained_binding_id,
            move_exits::holder_binding_namespace_id,
            move_exits::holder_binding_id,
            move_exits::removal_binding_namespace_id,
            move_exits::removal_binding_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: MoveExitKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.contained_binding_namespace_id,
                    key.contained_binding_id,
                    key.holder_binding_namespace_id,
                    key.holder_binding_id,
                    key.removal_binding_namespace_id,
                    key.removal_binding_id,
                ),
            )
        }
    }
    /// Sets the `container_namespace_id, container_id` columns of a
    /// `move_exits` row from one key on its builder.
    pub trait SetMoveExitContainerKey: Sized {
        /// Sets `container_namespace_id`, `container_id` from `key`.
        fn container_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `container_namespace_id`, `container_id` from `key`.
        #[inline]
        #[must_use]
        fn container_key(mut self, key: ::aps_assets::AssetKey) -> Self {
            self.container_key_ref(key);
            self
        }
    }
    impl<T> SetMoveExitContainerKey for T
    where
        T: ::diesel_builders::SetColumn<move_exits::container_namespace_id>
            + ::diesel_builders::SetColumn<move_exits::container_id>,
    {
        #[inline]
        fn container_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<move_exits::container_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<move_exits::container_id>::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(move_exits, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(move_exits, ::aps_assets::procedure_assets);
}
pub use move_exits_model::*;
pub mod photographs_model {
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
    /// Digital assets containing photographs.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_assets::assets,
        aps_assets::digital_assets
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_assets::digital_assets::namespace_id,
                ::aps_assets::digital_assets::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photograph_model_namespace_id,
                photograph_model_id,
                photograph_model_organization_namespace_id,
                photograph_model_organization_id
            ),
            (
                ::aps_resources::photograph_models::namespace_id,
                ::aps_resources::photograph_models::id,
                ::aps_resources::photograph_models::organization_namespace_id,
                ::aps_resources::photograph_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photograph_model_namespace_id,
                photograph_model_id,
                photograph_model_archived,
                photograph_model_organization_namespace_id,
                photograph_model_organization_id
            ),
            (
                ::aps_resources::photograph_models::namespace_id,
                ::aps_resources::photograph_models::id,
                ::aps_resources::photograph_models::archived,
                ::aps_resources::photograph_models::organization_namespace_id,
                ::aps_resources::photograph_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = photographs)]
    pub struct Photograph {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable asset identifier inherited from `digital_assets`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_assets::digital_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_assets::digital_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `photograph_model_id`.
        #[same_as(aps_assets::digital_assets::digital_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Image model instantiated by this photograph.
        #[same_as(aps_assets::digital_assets::digital_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `photograph_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `photograph_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::digital_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `photograph_model_id`.
        #[table_model(database_default)]
        #[infallible]
        photograph_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for Photograph {
        fn get_column_ref(
            &self,
        ) -> &<photographs::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for Photograph {
        fn get_column_ref(
            &self,
        ) -> &<photographs::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::digital_assets::namespace_id> for Photograph {
        fn get_column_ref(
            &self,
        ) -> &<photographs::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::digital_assets::id> for Photograph {
        fn get_column_ref(
            &self,
        ) -> &<photographs::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Photograph {
        fn get_column_ref(
            &self,
        ) -> &<photographs::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Photograph {
        fn get_column_ref(
            &self,
        ) -> &<photographs::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Photograph {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PhotographKey {
            PhotographKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `photographs`.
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
    pub struct PhotographKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `photographs` row from one key on its builder.
    pub trait SetPhotographKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PhotographKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PhotographKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPhotographKey for T
    where
        T: ::diesel::associations::HasTable<Table = photographs::table>
            + ::diesel_builders::SetColumn<photographs::namespace_id>
            + ::diesel_builders::SetColumn<photographs::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::digital_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::digital_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PhotographKey) -> &mut Self {
            ::diesel_builders::SetColumn::<photographs::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<photographs::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::assets::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::digital_assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::digital_assets::id>::set_column(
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
    /// Checks and sets the primary key of a `photographs` row from one key on
    /// its builder.
    pub trait TrySetPhotographKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PhotographKey,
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
            key: PhotographKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographKey for T
    where
        T: ::diesel::associations::HasTable<Table = photographs::table>
            + ::diesel_builders::TrySetColumn<photographs::namespace_id>
            + ::diesel_builders::TrySetColumn<photographs::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::digital_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::digital_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<photographs::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<photographs::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::assets::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_assets::assets::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_assets::digital_assets::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_assets::digital_assets::id>>::Error>,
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
            key: PhotographKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<photographs::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<photographs::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::digital_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::digital_assets::id>::try_set_column(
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
    impl From<PhotographKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: PhotographKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhotographKey> for ::aps_assets::DigitalAssetKey {
        #[inline]
        fn from(key: PhotographKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhotographKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PhotographKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PhotographKey>
        for (photographs::namespace_id, photographs::id)
    {
        type Output =
            <(photographs::namespace_id, photographs::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: PhotographKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(photographs, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(photographs, ::aps_assets::digital_assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        photographs,
        ::aps_resources::photograph_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(photographs, ::aps_resources::resources);
}
pub use photographs_model::*;
pub mod procedure_asset_choices_model {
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
    /// The alternative a run of an alternative step took for an asset flowing
    /// through it, with the alternative the step's expressions proposed on the
    /// device and why the performer took another. No proposal means the
    /// expressions did not reduce to one alternative.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        run_namespace_id,
        run_id,
        flowing_binding_namespace_id,
        flowing_binding_id,
        organization_namespace_id,
        organization_id
    ))]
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
                ::aps_assets::procedures::namespace_id,
                ::aps_assets::procedures::id,
                ::aps_assets::procedures::procedure_template_namespace_id,
                ::aps_assets::procedures::procedure_template_id,
                ::aps_assets::procedures::organization_namespace_id,
                ::aps_assets::procedures::organization_id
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
                ::aps_assets::procedures::namespace_id,
                ::aps_assets::procedures::id,
                ::aps_assets::procedures::parent_procedure_namespace_id,
                ::aps_assets::procedures::parent_procedure_id,
                ::aps_assets::procedures::organization_namespace_id,
                ::aps_assets::procedures::organization_id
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
                ::aps_assets::procedures::namespace_id,
                ::aps_assets::procedures::id,
                ::aps_assets::procedures::procedure_template_namespace_id,
                ::aps_assets::procedures::procedure_template_id,
                ::aps_assets::procedures::organization_namespace_id,
                ::aps_assets::procedures::organization_id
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
                ::aps_assets::procedure_template_step_alternatives::step_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::step_id,
                ::aps_assets::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::parent_template_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_id,
                ::aps_assets::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::organization_id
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
                ::aps_assets::procedure_template_step_alternatives::step_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::step_id,
                ::aps_assets::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::parent_template_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_id,
                ::aps_assets::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::organization_id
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
                ::aps_assets::procedures::organization_namespace_id,
                ::aps_assets::procedures::organization_id,
                ::aps_assets::procedures::namespace_id,
                ::aps_assets::procedures::id,
                ::aps_assets::procedures::archived
            )
        )
    )]
    #[diesel(table_name = procedure_asset_choices)]
    pub struct ProcedureAssetChoice {
        /// Namespace of `run_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_namespace_id: ::rosetta_uuid::Uuid,
        /// Run of the step that took the asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run the asset flows through.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step of the parent's template the run performs.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `chosen_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative the run took, its template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        chosen_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `flowing_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run's binding of the asset in the step's flow slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the runs.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `proposed_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        proposed_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Alternative the step's expressions proposed for the asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        proposed_template_id: Option<::rosetta_uuid::Uuid>,
        /// Why the performer took another alternative than the proposed one.
        override_reason: Option<String>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_asset_choices::run_namespace_id,
        procedure_asset_choices::run_id,
        procedure_asset_choices::flowing_binding_namespace_id,
        procedure_asset_choices::flowing_binding_id,
        procedure_asset_choices::step_namespace_id,
        procedure_asset_choices::step_id,
        procedure_asset_choices::organization_namespace_id,
        procedure_asset_choices::organization_id
    );
    impl ::diesel_builders::ValidateColumn<procedure_asset_choices::override_reason>
        for <procedure_asset_choices::table as ::diesel_builders::TableExt>::NewValues
    {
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
        for <procedure_asset_choices::table as ::diesel_builders::TableExt>::NewValues
    {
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
            ) && (*proposed_template_namespace_id).is_none() != (*proposed_template_id).is_none()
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
            ) =
                (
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
                    match (Some(override_reason.as_deref().is_some()), {
                        static PATTERN: ::std::sync::LazyLock<::regex::Regex> =
                            ::std::sync::LazyLock::new(|| {
                                ::regex::Regex::new(
                                        "[\0-\u{8}\u{e}-\u{1f}!-\u{84}\u{86}-\u{9f}¡-ᙿᚁ-\u{1fff}\u{200b}-‧\u{202a}-\u{202e}‰-⁞\u{2060}-⿿、-\u{10ffff}]",
                                    )
                                    .expect(
                                        "synql compiled the pattern when generating this crate",
                                    )
                            });
                        override_reason.as_deref().map(|text| PATTERN.is_match(text))
                    }) {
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
    /// The primary key of a row of `procedure_asset_choices`.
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
    pub struct ProcedureAssetChoiceKey {
        /// The `run_namespace_id` column of the key.
        pub run_namespace_id: ::rosetta_uuid::Uuid,
        /// The `run_id` column of the key.
        pub run_id: ::rosetta_uuid::Uuid,
        /// The `flowing_binding_namespace_id` column of the key.
        pub flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `flowing_binding_id` column of the key.
        pub flowing_binding_id: ::rosetta_uuid::Uuid,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_asset_choices` row from one key on
    /// its builder.
    pub trait SetProcedureAssetChoiceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureAssetChoiceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<procedure_asset_choices::flowing_binding_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_choices::flowing_binding_id>
            + ::diesel_builders::SetColumn<procedure_asset_choices::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_choices::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureAssetChoiceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_asset_choices::run_namespace_id>::set_column(
                self,
                key.run_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_asset_choices::run_id>::set_column(
                self, key.run_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_choices::flowing_binding_namespace_id,
            >::set_column(self, key.flowing_binding_namespace_id);
            ::diesel_builders::SetColumn::<procedure_asset_choices::flowing_binding_id>::set_column(
                self,
                key.flowing_binding_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_choices::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<procedure_asset_choices::organization_id>::set_column(
                self,
                key.organization_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_asset_choices` row from
    /// one key on its builder.
    pub trait TrySetProcedureAssetChoiceKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetChoiceKey,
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
            + ::diesel_builders::TrySetColumn<procedure_asset_choices::flowing_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_choices::flowing_binding_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_choices::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_choices::organization_id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_asset_choices::run_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_asset_choices::run_id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choices::flowing_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_asset_choices::flowing_binding_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_choices::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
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
            ::diesel_builders::TrySetColumn::<procedure_asset_choices::run_id>::try_set_column(
                self, key.run_id,
            )?;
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
        )
    {
        type Output = <(
            procedure_asset_choices::run_namespace_id,
            procedure_asset_choices::run_id,
            procedure_asset_choices::flowing_binding_namespace_id,
            procedure_asset_choices::flowing_binding_id,
            procedure_asset_choices::organization_namespace_id,
            procedure_asset_choices::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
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
        procedure_asset_choices,
        ::aps_assets::procedure_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choices,
        ::aps_assets::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choices,
        ::aps_assets::procedures
    );
}
pub use procedure_asset_choices_model::*;
pub mod procedure_asset_outcomes_model {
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
    /// What became of an asset flowing through a step under a parent run, at
    /// one iteration of the step. `again` sends the asset into the next
    /// iteration of a repeated step, `done` closes the step for it, and
    /// `failed` takes it out of the parent's flow. An outcome decided when a
    /// run completed names that run, and an asset failing outside a run names
    /// none.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = decided_by_id))]
    #[diesel(primary_key(
        parent_procedure_namespace_id,
        parent_procedure_id,
        step_namespace_id,
        step_id,
        flowing_binding_namespace_id,
        flowing_binding_id,
        iteration,
        organization_namespace_id,
        organization_id
    ))]
    #[table_model(foreign_key((outcome_id), (::aps_assets::asset_outcome_kinds::id)))]
    #[table_model(
        foreign_key((proposed_outcome_id), (::aps_assets::asset_outcome_kinds::id))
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
                ::aps_assets::procedures::namespace_id,
                ::aps_assets::procedures::id,
                ::aps_assets::procedures::procedure_template_namespace_id,
                ::aps_assets::procedures::procedure_template_id,
                ::aps_assets::procedures::organization_namespace_id,
                ::aps_assets::procedures::organization_id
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
                ::aps_assets::procedure_template_steps::namespace_id,
                ::aps_assets::procedure_template_steps::id,
                ::aps_assets::procedure_template_steps::parent_template_namespace_id,
                ::aps_assets::procedure_template_steps::parent_template_id,
                ::aps_assets::procedure_template_steps::organization_namespace_id,
                ::aps_assets::procedure_template_steps::organization_id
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
                ::aps_assets::procedures::namespace_id,
                ::aps_assets::procedures::id,
                ::aps_assets::procedures::parent_procedure_namespace_id,
                ::aps_assets::procedures::parent_procedure_id,
                ::aps_assets::procedures::organization_namespace_id,
                ::aps_assets::procedures::organization_id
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
                ::aps_assets::procedures::organization_namespace_id,
                ::aps_assets::procedures::organization_id,
                ::aps_assets::procedures::namespace_id,
                ::aps_assets::procedures::id,
                ::aps_assets::procedures::archived
            )
        )
    )]
    #[diesel(table_name = procedure_asset_outcomes)]
    pub struct ProcedureAssetOutcome {
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run the asset flows through.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step of the parent's template the asset flows through.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `flowing_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run's binding of the asset in the step's flow slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        flowing_binding_id: ::rosetta_uuid::Uuid,
        /// Iteration of the step the outcome ends.
        iteration: i64,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the parent run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// `again`, `done` or `failed`.
        #[infallible]
        outcome_id: String,
        /// Namespace of `run_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Completed run of the step whose assets the outcome decides.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        run_id: Option<::rosetta_uuid::Uuid>,
        /// Outcome the step's decision expression proposed on the device.
        #[infallible]
        proposed_outcome_id: Option<String>,
        /// Why the performer decided otherwise than the proposal.
        override_reason: Option<String>,
        /// Free-text note, the reason of a failure.
        note: Option<String>,
        /// connetto user who decided.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `decided_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// App installation that decided.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// When the outcome was decided, by the clock of the device that
        /// recorded it, under the same bound as a procedure's times.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        decided_at: ::rosetta_utc::TimestampUTC,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<procedure_asset_outcomes::iteration>
        for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues
    {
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
        for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues
    {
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
        for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues
    {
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
        for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(decided_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *decided_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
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
        for <procedure_asset_outcomes::table as ::diesel_builders::TableExt>::NewValues
    {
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
            if let (Some(decided_by_installation_namespace_id), Some(decided_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::decided_by_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_asset_outcomes::decided_by_installation_id,
                >>::may_get_column_ref(self),
            ) && (*decided_by_installation_namespace_id).is_none()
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
            if let (Some(decided_by_id), Some(decided_by_installation_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_asset_outcomes::decided_by_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_asset_outcomes::decided_by_installation_id,
                    >>::may_get_column_ref(self),
                )
                && (*decided_by_id).is_some() == (*decided_by_installation_id).is_some()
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
    /// The primary key of a row of `procedure_asset_outcomes`.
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
    pub struct ProcedureAssetOutcomeKey {
        /// The `parent_procedure_namespace_id` column of the key.
        pub parent_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_procedure_id` column of the key.
        pub parent_procedure_id: ::rosetta_uuid::Uuid,
        /// The `step_namespace_id` column of the key.
        pub step_namespace_id: ::rosetta_uuid::Uuid,
        /// The `step_id` column of the key.
        pub step_id: ::rosetta_uuid::Uuid,
        /// The `flowing_binding_namespace_id` column of the key.
        pub flowing_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `flowing_binding_id` column of the key.
        pub flowing_binding_id: ::rosetta_uuid::Uuid,
        /// The `iteration` column of the key.
        pub iteration: i64,
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_asset_outcomes` row from one key on
    /// its builder.
    pub trait SetProcedureAssetOutcomeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureAssetOutcomeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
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
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::parent_procedure_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::parent_procedure_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::step_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::step_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::flowing_binding_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::flowing_binding_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::iteration>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_asset_outcomes::organization_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureAssetOutcomeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::parent_procedure_namespace_id,
            >::set_column(self, key.parent_procedure_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::parent_procedure_id,
            >::set_column(self, key.parent_procedure_id);
            ::diesel_builders::SetColumn::<procedure_asset_outcomes::step_namespace_id>::set_column(
                self,
                key.step_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_asset_outcomes::step_id>::set_column(
                self,
                key.step_id,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::flowing_binding_namespace_id,
            >::set_column(self, key.flowing_binding_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::flowing_binding_id,
            >::set_column(self, key.flowing_binding_id);
            ::diesel_builders::SetColumn::<procedure_asset_outcomes::iteration>::set_column(
                self,
                key.iteration,
            );
            ::diesel_builders::SetColumn::<
                procedure_asset_outcomes::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<procedure_asset_outcomes::organization_id>::set_column(
                self,
                key.organization_id,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_asset_outcomes` row from
    /// one key on its builder.
    pub trait TrySetProcedureAssetOutcomeKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetOutcomeKey,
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
            key: ProcedureAssetOutcomeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureAssetOutcomeKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_asset_outcomes::table>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::parent_procedure_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::parent_procedure_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::step_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::step_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::flowing_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::flowing_binding_id>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::iteration>
            + ::diesel_builders::TrySetColumn<procedure_asset_outcomes::organization_namespace_id>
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
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedure_asset_outcomes::step_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<procedure_asset_outcomes::step_id>>::Error,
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
            <T as ::diesel_builders::ValidateColumn<procedure_asset_outcomes::iteration>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_asset_outcomes::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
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
            ::diesel_builders::TrySetColumn::<procedure_asset_outcomes::step_id>::try_set_column(
                self,
                key.step_id,
            )?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::flowing_binding_namespace_id,
            >::try_set_column(self, key.flowing_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                procedure_asset_outcomes::flowing_binding_id,
            >::try_set_column(self, key.flowing_binding_id)?;
            ::diesel_builders::TrySetColumn::<procedure_asset_outcomes::iteration>::try_set_column(
                self,
                key.iteration,
            )?;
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
        )
    {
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
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            i64,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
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
        procedure_asset_outcomes,
        ::aps_users::app_installations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_assets::asset_outcome_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_assets::procedure_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_assets::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_assets::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_asset_outcomes, ::aps_users::users);
}
pub use procedure_asset_outcomes_model::*;
pub mod procedure_assets_model {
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
    /// The only place a procedure names an asset. `asset_id` stays NULL when
    /// the asset's model is known but its identity is not tracked. The status
    /// is a copy of the procedure's, kept by the cascade, so closed procedures
    /// can be guarded and aborted or skipped ones excluded from the uniqueness
    /// of production and consumption. A row filling a child slot its step binds
    /// names the parent's row, and only rows without one count towards that
    /// uniqueness.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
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
                ::aps_assets::procedures::namespace_id,
                ::aps_assets::procedures::id,
                ::aps_assets::procedures::procedure_template_namespace_id,
                ::aps_assets::procedures::procedure_template_id,
                ::aps_assets::procedures::status_id,
                ::aps_assets::procedures::organization_namespace_id,
                ::aps_assets::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                slot_namespace_id,
                slot_id,
                procedure_template_namespace_id,
                procedure_template_id,
                slot_asset_model_namespace_id,
                slot_asset_model_id,
                slot_role_id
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
                asset_model_namespace_id,
                asset_model_id,
                slot_asset_model_namespace_id,
                slot_asset_model_id,
                asset_model_organization_namespace_id,
                asset_model_organization_id
            ),
            (
                ::aps_assets::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_assets::asset_model_ancestors::descendant_model_id,
                ::aps_assets::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_assets::asset_model_ancestors::ancestor_model_id,
                ::aps_assets::asset_model_ancestors::organization_namespace_id,
                ::aps_assets::asset_model_ancestors::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_namespace_id,
                asset_id,
                asset_model_namespace_id,
                asset_model_id,
                asset_organization_namespace_id,
                asset_organization_id
            ),
            (
                ::aps_assets::assets::namespace_id,
                ::aps_assets::assets::id,
                ::aps_assets::assets::model_namespace_id,
                ::aps_assets::assets::model_id,
                ::aps_assets::assets::organization_namespace_id,
                ::aps_assets::assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                procedure_namespace_id,
                procedure_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_assets::procedures::namespace_id,
                ::aps_assets::procedures::id,
                ::aps_assets::procedures::parent_procedure_namespace_id,
                ::aps_assets::procedures::parent_procedure_id,
                ::aps_assets::procedures::organization_namespace_id,
                ::aps_assets::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_procedure_asset_namespace_id,
                parent_procedure_asset_id,
                parent_procedure_namespace_id,
                parent_procedure_id,
                asset_model_namespace_id,
                asset_model_id,
                organization_namespace_id,
                organization_id
            ),
            (
                procedure_assets::namespace_id,
                procedure_assets::id,
                procedure_assets::procedure_namespace_id,
                procedure_assets::procedure_id,
                procedure_assets::asset_model_namespace_id,
                procedure_assets::asset_model_id,
                procedure_assets::organization_namespace_id,
                procedure_assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_namespace_id,
                asset_id,
                asset_archived,
                asset_organization_namespace_id,
                asset_organization_id
            ),
            (
                ::aps_assets::assets::namespace_id,
                ::aps_assets::assets::id,
                ::aps_assets::assets::archived,
                ::aps_assets::assets::organization_namespace_id,
                ::aps_assets::assets::organization_id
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
                ::aps_assets::procedures::organization_namespace_id,
                ::aps_assets::procedures::organization_id,
                ::aps_assets::procedures::namespace_id,
                ::aps_assets::procedures::id,
                ::aps_assets::procedures::archived
            )
        )
    )]
    #[diesel(table_name = procedure_assets)]
    pub struct ProcedureAsset {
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
        /// connetto organization owning the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Procedure binding the asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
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
        /// Namespace of `slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot the asset fills.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `slot_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        slot_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        slot_asset_model_id: ::rosetta_uuid::Uuid,
        /// Role of the slot.
        #[infallible]
        slot_role_id: String,
        /// Namespace of `asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the asset, equal to or below the slot's.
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
        /// Namespace of `asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Tracked asset, NULL when only its model is known.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `asset_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto organization owning the row named by `asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_organization_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `parent_procedure_asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent procedure's binding this row inherits through the step's slot
        /// binding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_asset_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `parent_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Parent of the procedure, set exactly on a row that inherits a parent
        /// binding.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_procedure_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Template of the procedure's parent, copied from the procedure on
        /// insert.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: Option<::rosetta_uuid::Uuid>,
        /// Archive state inherited from this resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `asset_id`.
        #[table_model(database_default)]
        #[infallible]
        asset_archived: bool,
        /// Archive state of the row named by `asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_assets::procedure_namespace_id,
        procedure_assets::procedure_id,
        procedure_assets::slot_namespace_id,
        procedure_assets::slot_id,
        procedure_assets::asset_namespace_id,
        procedure_assets::asset_id,
        procedure_assets::organization_namespace_id,
        procedure_assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_assets::namespace_id,
        procedure_assets::id,
        procedure_assets::procedure_namespace_id,
        procedure_assets::procedure_id,
        procedure_assets::asset_model_namespace_id,
        procedure_assets::asset_model_id,
        procedure_assets::organization_namespace_id,
        procedure_assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_assets::namespace_id,
        procedure_assets::id,
        procedure_assets::organization_namespace_id,
        procedure_assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_assets::namespace_id,
        procedure_assets::id,
        procedure_assets::procedure_namespace_id,
        procedure_assets::procedure_id,
        procedure_assets::organization_namespace_id,
        procedure_assets::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        procedure_assets::namespace_id,
        procedure_assets::id,
        procedure_assets::organization_namespace_id,
        procedure_assets::organization_id,
        procedure_assets::asset_namespace_id,
        procedure_assets::asset_id,
        procedure_assets::procedure_namespace_id,
        procedure_assets::procedure_id,
        procedure_assets::status_id
    );
    impl ::diesel_builders::ValidateRecord<procedure_assets::table>
        for <procedure_assets::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(asset_organization_namespace_id), Some(asset_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_organization_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_id,
                >>::may_get_column_ref(self),
            ) && (*asset_organization_namespace_id).is_none() != (*asset_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_assets::asset_organization_namespace_id::NAME,
                            crate::procedure_assets::asset_id::NAME,
                        ],
                        "(asset_organization_namespace_id IS NULL) = (asset_id IS NULL)",
                    ),
                );
            }
            if let (Some(asset_organization_id), Some(asset_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_organization_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_id,
                >>::may_get_column_ref(self),
            ) && (*asset_organization_id).is_none() != (*asset_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_assets::asset_organization_id::NAME,
                            crate::procedure_assets::asset_id::NAME,
                        ],
                        "(asset_organization_id IS NULL) = (asset_id IS NULL)",
                    ),
                );
            }
            if let (Some(parent_procedure_asset_id), Some(parent_procedure_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_assets::parent_procedure_asset_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_assets::parent_procedure_id,
                    >>::may_get_column_ref(self),
                )
                && (*parent_procedure_asset_id).is_none() != (*parent_procedure_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_assets::parent_procedure_asset_id::NAME,
                        crate::procedure_assets::parent_procedure_id::NAME,
                    ],
                    "(parent_procedure_asset_id IS NULL) = (parent_procedure_id IS NULL)",
                ));
            }
            if let (Some(parent_template_namespace_id), Some(parent_template_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::parent_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::parent_template_id,
                >>::may_get_column_ref(self),
            )
                && (*parent_template_namespace_id).is_none()
                    != (*parent_template_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_assets::parent_template_namespace_id::NAME,
                            crate::procedure_assets::parent_template_id::NAME,
                        ],
                        "(parent_template_namespace_id IS NULL) = (parent_template_id IS NULL)",
                    ),
                );
            }
            if let (Some(asset_namespace_id), Some(asset_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_id,
                >>::may_get_column_ref(self),
            ) && (*asset_namespace_id).is_none() != (*asset_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_assets::asset_namespace_id::NAME,
                            crate::procedure_assets::asset_id::NAME,
                        ],
                        "(asset_namespace_id IS NULL) = (asset_id IS NULL)",
                    ),
                );
            }
            if let (Some(parent_procedure_asset_namespace_id), Some(parent_procedure_asset_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::parent_procedure_asset_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::parent_procedure_asset_id,
                >>::may_get_column_ref(self),
            ) && (*parent_procedure_asset_namespace_id).is_none()
                != (*parent_procedure_asset_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_assets::parent_procedure_asset_namespace_id::NAME,
                        crate::procedure_assets::parent_procedure_asset_id::NAME,
                    ],
                    "(parent_procedure_asset_namespace_id IS NULL) = (parent_procedure_asset_id IS NULL)",
                ));
            }
            if let (Some(parent_procedure_namespace_id), Some(parent_procedure_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedure_assets::parent_procedure_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedure_assets::parent_procedure_id,
                    >>::may_get_column_ref(self),
                )
                && (*parent_procedure_namespace_id).is_none() != (*parent_procedure_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedure_assets::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedure_assets::parent_procedure_namespace_id::NAME,
                        crate::procedure_assets::parent_procedure_id::NAME,
                    ],
                    "(parent_procedure_namespace_id IS NULL) = (parent_procedure_id IS NULL)",
                ));
            }
            Ok(())
        }
    }
    impl ProcedureAsset {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureAssetKey {
            ProcedureAssetKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_assets`.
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
    pub struct ProcedureAssetKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_assets` row from one key on its
    /// builder.
    pub trait SetProcedureAssetKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureAssetKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureAssetKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureAssetKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_assets::table>
            + ::diesel_builders::SetColumn<procedure_assets::namespace_id>
            + ::diesel_builders::SetColumn<procedure_assets::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureAssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_assets::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `procedure_assets` row from one key
    /// on its builder.
    pub trait TrySetProcedureAssetKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetKey,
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
            key: ProcedureAssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureAssetKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_assets::table>
            + ::diesel_builders::TrySetColumn<procedure_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_assets::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_assets::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedure_assets::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ProcedureAssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<procedure_assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<procedure_assets::id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureAssetKey>
        for (procedure_assets::namespace_id, procedure_assets::id)
    {
        type Output = <(
            procedure_assets::namespace_id,
            procedure_assets::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureAssetKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_assets,
        ::aps_assets::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_assets,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_assets, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_assets,
        ::aps_resources::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_assets, ::aps_assets::procedures);
}
pub use procedure_assets_model::*;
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
    /// The value a procedure records for a parameter its template declares,
    /// next to the value its step instructed. The status is a copy of the
    /// procedure's, kept by the cascade.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        procedure_namespace_id,
        procedure_id,
        parameter_namespace_id,
        parameter_id,
        organization_namespace_id,
        organization_id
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
                ::aps_assets::procedures::namespace_id,
                ::aps_assets::procedures::id,
                ::aps_assets::procedures::procedure_template_namespace_id,
                ::aps_assets::procedures::procedure_template_id,
                ::aps_assets::procedures::status_id,
                ::aps_assets::procedures::organization_namespace_id,
                ::aps_assets::procedures::organization_id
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
                ::aps_value_declarations::procedure_template_parameters::namespace_id,
                ::aps_value_declarations::procedure_template_parameters::id,
                ::aps_value_declarations::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_value_declarations::procedure_template_parameters::procedure_template_id,
                ::aps_value_declarations::procedure_template_parameters::value_kind_id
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
                ::aps_assets::procedures::organization_namespace_id,
                ::aps_assets::procedures::organization_id,
                ::aps_assets::procedures::namespace_id,
                ::aps_assets::procedures::id,
                ::aps_assets::procedures::archived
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
        /// Value the run was instructed to use for a number parameter, its
        /// parent's step parameter, else the template default. The recording
        /// device sends it and the server checks it.
        instructed_number_value: Option<f64>,
        /// Value the run was instructed to use for a text parameter.
        instructed_text_value: Option<String>,
        /// Value the run was instructed to use for a boolean parameter.
        #[infallible]
        instructed_boolean_value: Option<bool>,
        /// Why the recorded value differs from the instructed one, or why a
        /// value outside a strict range stands.
        deviation_reason: Option<String>,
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
            if number_value.partial_cmp(&f64::NEG_INFINITY).is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_parameter_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_parameter_values::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if number_value.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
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
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::instructed_number_value>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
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
    impl ::diesel_builders::ValidateColumn<procedure_parameter_values::instructed_text_value>
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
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
        for <procedure_parameter_values::table as ::diesel_builders::TableExt>::NewValues
    {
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
            if let (Some(instructed_number_value), Some(value_kind_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::instructed_number_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_parameter_values::value_kind_id,
                >>::may_get_column_ref(self),
            ) && !((*instructed_number_value).is_none() || (value_kind_id.as_str() == "number"))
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
            ) && !(instructed_text_value.as_deref().is_none()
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
            ) && !((*instructed_boolean_value).is_none()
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
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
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
            + ::diesel_builders::SetColumn<procedure_parameter_values::parameter_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::organization_namespace_id>
            + ::diesel_builders::SetColumn<procedure_parameter_values::organization_id>,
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
            ::diesel_builders::SetColumn::<
                procedure_parameter_values::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<procedure_parameter_values::organization_id>::set_column(
                self,
                key.organization_id,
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
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::parameter_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<procedure_parameter_values::organization_id>,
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                procedure_parameter_values::organization_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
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
        )
    {
        type Output = <(
            procedure_parameter_values::procedure_namespace_id,
            procedure_parameter_values::procedure_id,
            procedure_parameter_values::parameter_namespace_id,
            procedure_parameter_values::parameter_id,
            procedure_parameter_values::organization_namespace_id,
            procedure_parameter_values::organization_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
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
                    key.organization_namespace_id,
                    key.organization_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_parameter_values,
        ::aps_value_declarations::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_parameter_values,
        ::aps_assets::procedures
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
    /// transitions are allowed. `failed` ends a run without its goal for every
    /// asset it binds, while `aborted` stops it before its end.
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
                ::aps_assets::procedure_template_step_alternatives::step_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::step_id,
                ::aps_assets::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::parent_template_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_id,
                ::aps_assets::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::organization_id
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
                parent_variable_namespace_id,
                parent_variable_id,
                parent_template_namespace_id,
                parent_template_id
            ),
            (
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::resource_namespace_id,
                ::aps_value_declarations::value_declarations::resource_id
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
        ::aps_assets::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_call_bindings,
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_template_call_bindings_model::*;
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
                ::aps_assets::procedure_template_rule_reads::rule_namespace_id,
                ::aps_assets::procedure_template_rule_reads::rule_id,
                ::aps_assets::procedure_template_rule_reads::name,
                ::aps_assets::procedure_template_rule_reads::organization_namespace_id,
                ::aps_assets::procedure_template_rule_reads::organization_id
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
                ::aps_assets::procedure_template_rule_reads::rule_namespace_id,
                ::aps_assets::procedure_template_rule_reads::rule_id,
                ::aps_assets::procedure_template_rule_reads::name,
                ::aps_assets::procedure_template_rule_reads::organization_namespace_id,
                ::aps_assets::procedure_template_rule_reads::organization_id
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
        ::aps_assets::procedure_template_rule_reads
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
                ::aps_assets::procedure_template_rules::namespace_id,
                ::aps_assets::procedure_template_rules::id,
                ::aps_assets::procedure_template_rules::organization_namespace_id,
                ::aps_assets::procedure_template_rules::organization_id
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
        ::aps_assets::procedure_template_rules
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
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id,
                ::aps_resources::procedure_templates::organization_namespace_id,
                ::aps_resources::procedure_templates::organization_id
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
        ::aps_resources::procedure_templates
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
                ::aps_assets::procedure_template_step_alternatives::step_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::step_id,
                ::aps_assets::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::parent_template_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_id,
                ::aps_assets::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::organization_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_organization_id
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
                ::aps_resources::procedure_template_slots::namespace_id,
                ::aps_resources::procedure_template_slots::id,
                ::aps_resources::procedure_template_slots::procedure_template_namespace_id,
                ::aps_resources::procedure_template_slots::procedure_template_id,
                ::aps_resources::procedure_template_slots::asset_model_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_id,
                ::aps_resources::procedure_template_slots::role_id,
                ::aps_resources::procedure_template_slots::organization_namespace_id,
                ::aps_resources::procedure_template_slots::organization_id,
                ::aps_resources::procedure_template_slots::asset_model_organization_namespace_id,
                ::aps_resources::procedure_template_slots::asset_model_organization_id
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
                ::aps_assets::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_assets::asset_model_ancestors::descendant_model_id,
                ::aps_assets::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_assets::asset_model_ancestors::ancestor_model_id,
                ::aps_assets::asset_model_ancestors::organization_namespace_id,
                ::aps_assets::asset_model_ancestors::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (child_role_id, parent_role_id),
            (
                ::aps_assets::slot_role_pairs::child_role_id,
                ::aps_assets::slot_role_pairs::parent_role_id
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
        pub fn slot_role_pair_key(&self) -> ::aps_assets::SlotRolePairKey {
            ::aps_assets::SlotRolePairKey {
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
        fn slot_role_pair_key_ref(&mut self, key: ::aps_assets::SlotRolePairKey) -> &mut Self;
        /// Sets `child_role_id`, `parent_role_id` from `key`.
        #[inline]
        #[must_use]
        fn slot_role_pair_key(mut self, key: ::aps_assets::SlotRolePairKey) -> Self {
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
        fn slot_role_pair_key_ref(&mut self, key: ::aps_assets::SlotRolePairKey) -> &mut Self {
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
        ::aps_assets::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_resources::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_assets::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_slot_bindings,
        ::aps_assets::slot_role_pairs
    );
}
pub use procedure_template_slot_bindings_model::*;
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
    #[diesel(belongs_to(aps_assets::StepCase, foreign_key = case_id))]
    #[diesel(belongs_to(aps_assets::StatementAction, foreign_key = action_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((case_id), (::aps_assets::step_cases::id)))]
    #[table_model(foreign_key((action_id), (::aps_assets::statement_actions::id)))]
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
                step_namespace_id,
                step_id,
                procedure_template_namespace_id,
                procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_assets::procedure_template_steps::namespace_id,
                ::aps_assets::procedure_template_steps::id,
                ::aps_assets::procedure_template_steps::parent_template_namespace_id,
                ::aps_assets::procedure_template_steps::parent_template_id,
                ::aps_assets::procedure_template_steps::organization_namespace_id,
                ::aps_assets::procedure_template_steps::organization_id
            )
        )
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
                ::aps_assets::procedure_template_steps::namespace_id,
                ::aps_assets::procedure_template_steps::id,
                ::aps_assets::procedure_template_steps::parent_template_namespace_id,
                ::aps_assets::procedure_template_steps::parent_template_id,
                ::aps_assets::procedure_template_steps::organization_namespace_id,
                ::aps_assets::procedure_template_steps::organization_id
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
        ::aps_assets::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_assets::statement_actions
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_statements,
        ::aps_assets::step_cases
    );
}
pub use procedure_template_statements_model::*;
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
                child_template_namespace_id,
                child_template_id,
                child_template_organization_namespace_id,
                child_template_organization_id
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
                rule_namespace_id,
                rule_id,
                parent_template_namespace_id,
                parent_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_assets::procedure_template_rules::namespace_id,
                ::aps_assets::procedure_template_rules::id,
                ::aps_assets::procedure_template_rules::procedure_template_namespace_id,
                ::aps_assets::procedure_template_rules::procedure_template_id,
                ::aps_assets::procedure_template_rules::organization_namespace_id,
                ::aps_assets::procedure_template_rules::organization_id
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
                ::aps_assets::procedure_template_steps::namespace_id,
                ::aps_assets::procedure_template_steps::id,
                ::aps_assets::procedure_template_steps::parent_template_namespace_id,
                ::aps_assets::procedure_template_steps::parent_template_id,
                ::aps_assets::procedure_template_steps::organization_namespace_id,
                ::aps_assets::procedure_template_steps::organization_id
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
                ::aps_resources::procedure_templates::namespace_id,
                ::aps_resources::procedure_templates::id,
                ::aps_resources::procedure_templates::archived,
                ::aps_resources::procedure_templates::organization_namespace_id,
                ::aps_resources::procedure_templates::organization_id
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
            ) && ((*parent_template_namespace_id == *child_template_namespace_id)
                && (*parent_template_id == *child_template_id))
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
                        "(parent_template_namespace_id, parent_template_id) <> (child_template_namespace_id, child_template_id)",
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
        ::aps_assets::procedure_template_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_alternatives,
        ::aps_assets::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_alternatives,
        ::aps_resources::procedure_templates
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
                ::aps_assets::procedure_template_steps::namespace_id,
                ::aps_assets::procedure_template_steps::id,
                ::aps_assets::procedure_template_steps::parent_template_namespace_id,
                ::aps_assets::procedure_template_steps::parent_template_id,
                ::aps_assets::procedure_template_steps::position,
                ::aps_assets::procedure_template_steps::organization_namespace_id,
                ::aps_assets::procedure_template_steps::organization_id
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
                ::aps_assets::procedure_template_steps::namespace_id,
                ::aps_assets::procedure_template_steps::id,
                ::aps_assets::procedure_template_steps::parent_template_namespace_id,
                ::aps_assets::procedure_template_steps::parent_template_id,
                ::aps_assets::procedure_template_steps::position,
                ::aps_assets::procedure_template_steps::organization_namespace_id,
                ::aps_assets::procedure_template_steps::organization_id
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
        ::aps_assets::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_edges,
        ::aps_resources::procedure_templates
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
    /// The value a parent template fixes for a parameter of a step
    /// alternative's child template, replacing the child's default in that
    /// step.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(
        step_namespace_id,
        step_id,
        parent_template_namespace_id,
        parent_template_id,
        parameter_namespace_id,
        parameter_id,
        organization_namespace_id,
        organization_id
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
                organization_id,
                child_template_organization_namespace_id,
                child_template_organization_id
            ),
            (
                ::aps_assets::procedure_template_step_alternatives::step_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::step_id,
                ::aps_assets::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::parent_template_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_id,
                ::aps_assets::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::organization_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_organization_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_organization_id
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
                ::aps_value_declarations::procedure_template_parameters::namespace_id,
                ::aps_value_declarations::procedure_template_parameters::id,
                ::aps_value_declarations::procedure_template_parameters::procedure_template_namespace_id,
                ::aps_value_declarations::procedure_template_parameters::procedure_template_id,
                ::aps_value_declarations::procedure_template_parameters::value_kind_id,
                ::aps_value_declarations::procedure_template_parameters::organization_namespace_id,
                ::aps_value_declarations::procedure_template_parameters::organization_id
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
            if number_value.partial_cmp(&f64::NEG_INFINITY).is_none_or(::core::cmp::Ordering::is_le)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_step_parameters::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::procedure_template_step_parameters::number_value::NAME],
                        "number_value > '-Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            if number_value.partial_cmp(&f64::INFINITY).is_none_or(::core::cmp::Ordering::is_ge) {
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
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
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
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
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
            + ::diesel_builders::SetColumn<procedure_template_step_parameters::parameter_id>
            + ::diesel_builders::SetColumn<
                procedure_template_step_parameters::organization_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_step_parameters::organization_id>,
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
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::organization_namespace_id,
            >::set_column(self, key.organization_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_step_parameters::organization_id,
            >::set_column(self, key.organization_id);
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
            > + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::parameter_id>
            + ::diesel_builders::TrySetColumn<
                procedure_template_step_parameters::organization_namespace_id,
            > + ::diesel_builders::TrySetColumn<procedure_template_step_parameters::organization_id>,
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
        )
    {
        type Output = <(
            procedure_template_step_parameters::step_namespace_id,
            procedure_template_step_parameters::step_id,
            procedure_template_step_parameters::parent_template_namespace_id,
            procedure_template_step_parameters::parent_template_id,
            procedure_template_step_parameters::parameter_namespace_id,
            procedure_template_step_parameters::parameter_id,
            procedure_template_step_parameters::organization_namespace_id,
            procedure_template_step_parameters::organization_id,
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
        ::aps_value_declarations::procedure_template_parameters
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_assets::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_step_parameters,
        ::aps_resources::procedure_templates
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
                for_each_variable_namespace_id,
                for_each_variable_id,
                for_each_variable_value_kind_id,
                for_each_variable_storage_id,
                parent_template_namespace_id,
                parent_template_id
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
                ::aps_assets::procedure_template_rules::namespace_id,
                ::aps_assets::procedure_template_rules::id,
                ::aps_assets::procedure_template_rules::procedure_template_namespace_id,
                ::aps_assets::procedure_template_rules::procedure_template_id,
                ::aps_assets::procedure_template_rules::organization_namespace_id,
                ::aps_assets::procedure_template_rules::organization_id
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
                ::aps_assets::procedure_template_rules::namespace_id,
                ::aps_assets::procedure_template_rules::id,
                ::aps_assets::procedure_template_rules::procedure_template_namespace_id,
                ::aps_assets::procedure_template_rules::procedure_template_id,
                ::aps_assets::procedure_template_rules::organization_namespace_id,
                ::aps_assets::procedure_template_rules::organization_id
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
            if let (Some(decision_rule_id), Some(repeated)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::decision_rule_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_template_steps::repeated,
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
                        "decision_rule_id IS NULL OR repeated",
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
        ::aps_assets::procedure_template_rules
    );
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
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_template_steps_model::*;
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
    /// template runs as a parent procedure whose children each execute one
    /// alternative of one of its steps, once, or over a share of the assets
    /// flowing through the step, at one iteration of a repeated step.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_resources::TableName, foreign_key = table_name_id))]
    #[diesel(belongs_to(aps_assets::ProcedureStatus, foreign_key = status_id))]
    #[diesel(belongs_to(aps_users::User, foreign_key = performed_by_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(foreign_key((status_id), (::aps_assets::procedure_statuses::id)))]
    #[table_model(foreign_key((performed_by_id), (::aps_users::users::id)))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                performed_by_installation_namespace_id,
                performed_by_installation_id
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
                ::aps_assets::procedure_template_step_alternatives::step_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::step_id,
                ::aps_assets::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::parent_template_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_assets::procedure_template_step_alternatives::child_template_id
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
        /// Lifecycle status, `planned`, `in_progress`, `completed`, `failed`,
        /// `aborted` or `skipped`. Only a step is skipped, and skipping a
        /// non-optional step records a deviation whose reason is in `note`. A
        /// failed run reached its end without its goal, with the reason in
        /// `note`.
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
        /// Iteration of a repeated step this run performs, 1 for every other
        /// run.
        #[table_model(database_default)]
        iteration: i64,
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
        /// Namespace of `performed_by_installation_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        performed_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto app installation that performed the procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        performed_by_installation_id: Option<::rosetta_uuid::Uuid>,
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
    impl ::diesel_builders::ValidateColumn<procedures::iteration>
        for <procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(iteration: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if iteration < &1i64 {
                return Err(::validation_errors::ValidationError::greater_than_value(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::procedures::iteration::NAME,
                    1f64,
                ));
            }
            Ok(())
        }
    }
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
                Some(performed_by_installation_namespace_id),
                Some(performed_by_installation_id),
            ) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        procedures::performed_by_installation_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        procedures::performed_by_installation_id,
                    >>::may_get_column_ref(self),
                )
                && (*performed_by_installation_namespace_id).is_none()
                    != (*performed_by_installation_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::performed_by_installation_namespace_id::NAME,
                        crate::procedures::performed_by_installation_id::NAME,
                    ],
                    "(performed_by_installation_namespace_id IS NULL) = (performed_by_installation_id IS NULL)",
                ));
            }
            if let (Some(performed_by_id), Some(performed_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_installation_id,
                >>::may_get_column_ref(self),
            )
                && !((*performed_by_id).is_none()
                    || (*performed_by_installation_id).is_none())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::performed_by_id::NAME,
                            crate::procedures::performed_by_installation_id::NAME,
                        ],
                        "performed_by_id IS NULL OR performed_by_installation_id IS NULL",
                    ),
                );
            }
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
            if let (Some(iteration), Some(step_id)) = (
                <Self as diesel_builders::MayGetColumn<procedures::iteration>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::step_id>>::may_get_column_ref(
                    self,
                ),
            ) && !((*iteration == 1i64) || (*step_id).is_some())
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::procedures::iteration::NAME, crate::procedures::step_id::NAME],
                    "iteration = 1 OR step_id IS NOT NULL",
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
            if let (Some(status_id), Some(started_at), Some(ended_at), Some(note)) = (
                <Self as diesel_builders::MayGetColumn<procedures::status_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::started_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::ended_at>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<procedures::note>>::may_get_column_ref(self),
            ) && (match (
                Some(status_id.as_str() != "failed"),
                match (
                    Some(
                        ((*started_at).is_some() && (*ended_at).is_some())
                            && note.as_deref().is_some(),
                    ),
                    {
                        static PATTERN: ::std::sync::LazyLock<::regex::Regex> =
                            ::std::sync::LazyLock::new(|| {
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
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::procedures::status_id::NAME,
                        crate::procedures::started_at::NAME,
                        crate::procedures::ended_at::NAME,
                        crate::procedures::note::NAME,
                    ],
                    "status_id <> 'failed' OR (started_at IS NOT NULL AND ended_at IS NOT NULL AND note IS NOT NULL AND (note ~ '[^[:space:]]'))",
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
            if let (
                Some(status_id),
                Some(performed_by_id),
                Some(performed_by_installation_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedures::performed_by_installation_id,
                >>::may_get_column_ref(self),
            )
                && !((((status_id.as_str() != "in_progress")
                    && (status_id.as_str() != "completed"))
                    && (status_id.as_str() != "failed"))
                    || ((*performed_by_id).is_some()
                        != (*performed_by_installation_id).is_some()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedures::status_id::NAME,
                            crate::procedures::performed_by_id::NAME,
                            crate::procedures::performed_by_installation_id::NAME,
                        ],
                        "status_id NOT IN ('in_progress', 'completed', 'failed') OR ((performed_by_id IS NOT NULL) <> (performed_by_installation_id IS NOT NULL))",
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
        /// Returns the key of the `procedure_template_step_alternatives` row
        /// that foreign key `procedures (step_namespace_id, step_id,
        /// parent_template_namespace_id, parent_template_id,
        /// procedure_template_namespace_id, procedure_template_id) REFERENCES
        /// procedure_template_step_alternatives (step_namespace_id, step_id,
        /// parent_template_namespace_id, parent_template_id,
        /// child_template_namespace_id, child_template_id)` references, or
        /// `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn procedure_template_step_alternative_key(
            &self,
        ) -> Option<::aps_assets::ProcedureTemplateStepAlternativeKey> {
            Some(::aps_assets::ProcedureTemplateStepAlternativeKey {
                step_namespace_id: self.step_namespace_id?,
                step_id: self.step_id?,
                parent_template_namespace_id: self.parent_template_namespace_id?,
                parent_template_id: self.parent_template_id?,
                child_template_namespace_id: self.procedure_template_namespace_id,
                child_template_id: self.procedure_template_id,
            })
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
    /// Sets the `step_namespace_id, step_id, parent_template_namespace_id,
    /// parent_template_id, procedure_template_namespace_id,
    /// procedure_template_id` columns of a `procedures` row from one key on its
    /// builder.
    pub trait SetProcedureProcedureTemplateStepAlternativeKey: Sized {
        /// Sets `step_namespace_id`, `step_id`, `parent_template_namespace_id`,
        /// `parent_template_id`, `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        fn procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_assets::ProcedureTemplateStepAlternativeKey,
        ) -> &mut Self;
        /// Sets `step_namespace_id`, `step_id`, `parent_template_namespace_id`,
        /// `parent_template_id`, `procedure_template_namespace_id`,
        /// `procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn procedure_template_step_alternative_key(
            mut self,
            key: ::aps_assets::ProcedureTemplateStepAlternativeKey,
        ) -> Self {
            self.procedure_template_step_alternative_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureProcedureTemplateStepAlternativeKey for T
    where
        T: ::diesel_builders::SetColumn<procedures::step_namespace_id>
            + ::diesel_builders::SetColumn<procedures::step_id>
            + ::diesel_builders::SetColumn<procedures::parent_template_namespace_id>
            + ::diesel_builders::SetColumn<procedures::parent_template_id>
            + ::diesel_builders::SetColumn<procedures::procedure_template_namespace_id>
            + ::diesel_builders::SetColumn<procedures::procedure_template_id>,
    {
        #[inline]
        fn procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_assets::ProcedureTemplateStepAlternativeKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<procedures::step_namespace_id>::set_column(
                self,
                key.step_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::step_id>::set_column(self, key.step_id);
            ::diesel_builders::SetColumn::<procedures::parent_template_namespace_id>::set_column(
                self,
                key.parent_template_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::parent_template_id>::set_column(
                self,
                key.parent_template_id,
            );
            ::diesel_builders::SetColumn::<procedures::procedure_template_namespace_id>::set_column(
                self,
                key.child_template_namespace_id,
            );
            ::diesel_builders::SetColumn::<procedures::procedure_template_id>::set_column(
                self,
                key.child_template_id,
            );
            self
        }
    }
    /// Checks and sets the `step_namespace_id, step_id,
    /// parent_template_namespace_id, parent_template_id,
    /// procedure_template_namespace_id, procedure_template_id` columns of a
    /// `procedures` row from one key on its builder.
    pub trait TrySetProcedureProcedureTemplateStepAlternativeKey: Sized {
        /// Checks and sets `step_namespace_id`, `step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `procedure_template_namespace_id`, `procedure_template_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_assets::ProcedureTemplateStepAlternativeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `step_namespace_id`, `step_id`,
        /// `parent_template_namespace_id`, `parent_template_id`,
        /// `procedure_template_namespace_id`, `procedure_template_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_procedure_template_step_alternative_key(
            mut self,
            key: ::aps_assets::ProcedureTemplateStepAlternativeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_procedure_template_step_alternative_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProcedureProcedureTemplateStepAlternativeKey for T
    where
        T: ::diesel_builders::TrySetColumn<procedures::step_namespace_id>
            + ::diesel_builders::TrySetColumn<procedures::step_id>
            + ::diesel_builders::TrySetColumn<procedures::parent_template_namespace_id>
            + ::diesel_builders::TrySetColumn<procedures::parent_template_id>
            + ::diesel_builders::TrySetColumn<procedures::procedure_template_namespace_id>
            + ::diesel_builders::TrySetColumn<procedures::procedure_template_id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedures::step_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedures::step_id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    procedures::parent_template_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<procedures::parent_template_id>>::Error>,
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
        fn try_procedure_template_step_alternative_key_ref(
            &mut self,
            key: ::aps_assets::ProcedureTemplateStepAlternativeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<procedures::step_namespace_id>::try_set_column(
                self,
                key.step_namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<procedures::step_id>::try_set_column(
                self,
                key.step_id,
            )?;
            ::diesel_builders::TrySetColumn::<
                procedures::parent_template_namespace_id,
            >::try_set_column(self, key.parent_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedures::parent_template_id>::try_set_column(
                self,
                key.parent_template_id,
            )?;
            ::diesel_builders::TrySetColumn::<
                procedures::procedure_template_namespace_id,
            >::try_set_column(self, key.child_template_namespace_id)?;
            ::diesel_builders::TrySetColumn::<procedures::procedure_template_id>::try_set_column(
                self,
                key.child_template_id,
            )?;
            Ok(self)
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
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_users::app_installations);
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_assets::procedure_statuses);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_assets::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedures,
        ::aps_resources::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_resources::table_names);
    ::diesel::allow_tables_to_appear_in_same_query!(procedures, ::aps_users::users);
}
pub use procedures_model::*;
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
