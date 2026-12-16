#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_assets;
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
    ::diesel::allow_tables_to_appear_in_same_query!(asset_model_ancestors, aps_assets::assets);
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
    #[diesel(belongs_to(aps_procedure_assets::AssetMoveKind, foreign_key = kind_id))]
    #[diesel(
        belongs_to(aps_procedure_templates::ProcedureStatus, foreign_key = status_id)
    )]
    #[diesel(primary_key(
        contained_binding_namespace_id,
        contained_binding_id,
        holder_binding_namespace_id,
        holder_binding_id,
        kind_id
    ))]
    #[table_model(
        foreign_key((kind_id), (::aps_procedure_assets::asset_move_kinds::id))
    )]
    #[table_model(
        foreign_key((status_id), (::aps_procedure_templates::procedure_statuses::id))
    )]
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
                ::aps_procedure_assets::procedure_assets::namespace_id,
                ::aps_procedure_assets::procedure_assets::id,
                ::aps_procedure_assets::procedure_assets::organization_namespace_id,
                ::aps_procedure_assets::procedure_assets::organization_id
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
                ::aps_procedure_assets::procedure_assets::namespace_id,
                ::aps_procedure_assets::procedure_assets::id,
                ::aps_procedure_assets::procedure_assets::organization_namespace_id,
                ::aps_procedure_assets::procedure_assets::organization_id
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_moves,
        ::aps_procedure_assets::asset_move_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(asset_moves, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_moves,
        ::aps_procedure_assets::procedure_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_moves,
        ::aps_procedure_templates::procedure_statuses
    );
}
pub use asset_moves_model::*;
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
                ::aps_procedure_assets::procedure_assets::namespace_id,
                ::aps_procedure_assets::procedure_assets::id,
                ::aps_procedure_assets::procedure_assets::organization_namespace_id,
                ::aps_procedure_assets::procedure_assets::organization_id,
                ::aps_procedure_assets::procedure_assets::asset_namespace_id,
                ::aps_procedure_assets::procedure_assets::asset_id,
                ::aps_procedure_assets::procedure_assets::procedure_namespace_id,
                ::aps_procedure_assets::procedure_assets::procedure_id,
                ::aps_procedure_assets::procedure_assets::status_id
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_uses,
        ::aps_procedure_assets::procedure_assets
    );
}
pub use asset_uses_model::*;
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
            (
                container_model_namespace_id,
                container_model_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::container_models::namespace_id,
                ::aps_resources::container_models::id,
                ::aps_resources::container_models::organization_namespace_id,
                ::aps_resources::container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                contained_asset_model_namespace_id,
                contained_asset_model_id,
                contained_asset_model_organization_namespace_id,
                contained_asset_model_organization_id
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::organization_namespace_id,
                ::aps_resources::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                container_model_namespace_id,
                container_model_id,
                project_namespace_id,
                project_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_resources::asset_models::namespace_id,
                ::aps_resources::asset_models::id,
                ::aps_resources::asset_models::project_namespace_id,
                ::aps_resources::asset_models::project_id,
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
                contained_asset_model_archived,
                contained_asset_model_organization_namespace_id,
                contained_asset_model_organization_id
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::archived,
                ::aps_resources::physical_asset_models::organization_namespace_id,
                ::aps_resources::physical_asset_models::organization_id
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
        /// Namespace of `contained_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `contained_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_asset_model_organization_id: ::rosetta_uuid::Uuid,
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
        container_compatibility_rules::contained_asset_model_id,
        container_compatibility_rules::organization_namespace_id,
        container_compatibility_rules::organization_id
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
pub mod container_occupancies_model {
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
    /// One row per completed placement and compatibility rule its asset counts
    /// against in its container, from the time it entered.
    #[diesel(primary_key(
        contained_binding_namespace_id,
        contained_binding_id,
        holder_binding_namespace_id,
        holder_binding_id,
        rule_namespace_id,
        rule_id
    ))]
    #[table_model(
        foreign_key(
            (rule_namespace_id, rule_id),
            (
                ::aps_procedure_assets::container_compatibility_rules::namespace_id,
                ::aps_procedure_assets::container_compatibility_rules::id
            )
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
                ::aps_procedure_assets::procedure_assets::namespace_id,
                ::aps_procedure_assets::procedure_assets::id,
                ::aps_procedure_assets::procedure_assets::organization_namespace_id,
                ::aps_procedure_assets::procedure_assets::organization_id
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
                ::aps_procedure_assets::procedure_assets::namespace_id,
                ::aps_procedure_assets::procedure_assets::id,
                ::aps_procedure_assets::procedure_assets::organization_namespace_id,
                ::aps_procedure_assets::procedure_assets::organization_id
            )
        )
    )]
    #[diesel(table_name = container_occupancies)]
    pub struct ContainerOccupancy {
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
        /// Namespace of `rule_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_namespace_id: ::rosetta_uuid::Uuid,
        /// Rule the placed asset counts against.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the placement.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_namespace_id: ::rosetta_uuid::Uuid,
        /// Container.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_id: ::rosetta_uuid::Uuid,
        /// When the placement completed.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        entered_at: ::rosetta_utc::TimestampUTC,
    }
    impl ContainerOccupancy {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerOccupancyKey {
            ContainerOccupancyKey {
                contained_binding_namespace_id: self.contained_binding_namespace_id,
                contained_binding_id: self.contained_binding_id,
                holder_binding_namespace_id: self.holder_binding_namespace_id,
                holder_binding_id: self.holder_binding_id,
                rule_namespace_id: self.rule_namespace_id,
                rule_id: self.rule_id,
            }
        }
        /// Returns the key of the `container_compatibility_rules` row that
        /// foreign key `container_occupancies (rule_namespace_id, rule_id)
        /// REFERENCES container_compatibility_rules (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn rule_key(&self) -> ::aps_procedure_assets::ContainerCompatibilityRuleKey {
            ::aps_procedure_assets::ContainerCompatibilityRuleKey {
                namespace_id: self.rule_namespace_id,
                id: self.rule_id,
            }
        }
        /// Returns the key of the `assets` row that foreign key
        /// `container_occupancies (container_namespace_id, container_id)
        /// REFERENCES assets (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn container_key(&self) -> ::aps_assets::AssetKey {
            ::aps_assets::AssetKey {
                namespace_id: self.container_namespace_id,
                id: self.container_id,
            }
        }
    }
    /// The primary key of a row of `container_occupancies`.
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
    pub struct ContainerOccupancyKey {
        /// The `contained_binding_namespace_id` column of the key.
        pub contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `contained_binding_id` column of the key.
        pub contained_binding_id: ::rosetta_uuid::Uuid,
        /// The `holder_binding_namespace_id` column of the key.
        pub holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// The `holder_binding_id` column of the key.
        pub holder_binding_id: ::rosetta_uuid::Uuid,
        /// The `rule_namespace_id` column of the key.
        pub rule_namespace_id: ::rosetta_uuid::Uuid,
        /// The `rule_id` column of the key.
        pub rule_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_occupancies` row from one key on
    /// its builder.
    pub trait SetContainerOccupancyKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerOccupancyKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerOccupancyKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerOccupancyKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_occupancies::table>
            + ::diesel_builders::SetColumn<container_occupancies::contained_binding_namespace_id>
            + ::diesel_builders::SetColumn<container_occupancies::contained_binding_id>
            + ::diesel_builders::SetColumn<container_occupancies::holder_binding_namespace_id>
            + ::diesel_builders::SetColumn<container_occupancies::holder_binding_id>
            + ::diesel_builders::SetColumn<container_occupancies::rule_namespace_id>
            + ::diesel_builders::SetColumn<container_occupancies::rule_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerOccupancyKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_occupancies::contained_binding_namespace_id,
            >::set_column(self, key.contained_binding_namespace_id);
            ::diesel_builders::SetColumn::<container_occupancies::contained_binding_id>::set_column(
                self,
                key.contained_binding_id,
            );
            ::diesel_builders::SetColumn::<
                container_occupancies::holder_binding_namespace_id,
            >::set_column(self, key.holder_binding_namespace_id);
            ::diesel_builders::SetColumn::<container_occupancies::holder_binding_id>::set_column(
                self,
                key.holder_binding_id,
            );
            ::diesel_builders::SetColumn::<container_occupancies::rule_namespace_id>::set_column(
                self,
                key.rule_namespace_id,
            );
            ::diesel_builders::SetColumn::<container_occupancies::rule_id>::set_column(
                self,
                key.rule_id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerOccupancyKey>
        for (
            container_occupancies::contained_binding_namespace_id,
            container_occupancies::contained_binding_id,
            container_occupancies::holder_binding_namespace_id,
            container_occupancies::holder_binding_id,
            container_occupancies::rule_namespace_id,
            container_occupancies::rule_id,
        )
    {
        type Output = <(
            container_occupancies::contained_binding_namespace_id,
            container_occupancies::contained_binding_id,
            container_occupancies::holder_binding_namespace_id,
            container_occupancies::holder_binding_id,
            container_occupancies::rule_namespace_id,
            container_occupancies::rule_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ContainerOccupancyKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.contained_binding_namespace_id,
                    key.contained_binding_id,
                    key.holder_binding_namespace_id,
                    key.holder_binding_id,
                    key.rule_namespace_id,
                    key.rule_id,
                ),
            )
        }
    }
    /// Sets the `rule_namespace_id, rule_id` columns of a
    /// `container_occupancies` row from one key on its builder.
    pub trait SetContainerOccupancyRuleKey: Sized {
        /// Sets `rule_namespace_id`, `rule_id` from `key`.
        fn rule_key_ref(
            &mut self,
            key: ::aps_procedure_assets::ContainerCompatibilityRuleKey,
        ) -> &mut Self;
        /// Sets `rule_namespace_id`, `rule_id` from `key`.
        #[inline]
        #[must_use]
        fn rule_key(mut self, key: ::aps_procedure_assets::ContainerCompatibilityRuleKey) -> Self {
            self.rule_key_ref(key);
            self
        }
    }
    impl<T> SetContainerOccupancyRuleKey for T
    where
        T: ::diesel_builders::SetColumn<container_occupancies::rule_namespace_id>
            + ::diesel_builders::SetColumn<container_occupancies::rule_id>,
    {
        #[inline]
        fn rule_key_ref(
            &mut self,
            key: ::aps_procedure_assets::ContainerCompatibilityRuleKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<container_occupancies::rule_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<container_occupancies::rule_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `container_namespace_id, container_id` columns of a
    /// `container_occupancies` row from one key on its builder.
    pub trait SetContainerOccupancyContainerKey: Sized {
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
    impl<T> SetContainerOccupancyContainerKey for T
    where
        T: ::diesel_builders::SetColumn<container_occupancies::container_namespace_id>
            + ::diesel_builders::SetColumn<container_occupancies::container_id>,
    {
        #[inline]
        fn container_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_occupancies::container_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<container_occupancies::container_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(container_occupancies, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_occupancies,
        ::aps_procedure_assets::container_compatibility_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_occupancies,
        ::aps_procedure_assets::procedure_assets
    );
}
pub use container_occupancies_model::*;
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
                ::aps_procedure_assets::procedure_assets::namespace_id,
                ::aps_procedure_assets::procedure_assets::id,
                ::aps_procedure_assets::procedure_assets::organization_namespace_id,
                ::aps_procedure_assets::procedure_assets::organization_id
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
                ::aps_procedure_assets::procedure_assets::namespace_id,
                ::aps_procedure_assets::procedure_assets::id,
                ::aps_procedure_assets::procedure_assets::organization_namespace_id,
                ::aps_procedure_assets::procedure_assets::organization_id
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        move_exits,
        ::aps_procedure_assets::procedure_assets
    );
}
pub use move_exits_model::*;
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
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id,
                ::aps_procedure_templates::procedures::procedure_template_namespace_id,
                ::aps_procedure_templates::procedures::procedure_template_id,
                ::aps_procedure_templates::procedures::status_id,
                ::aps_procedure_templates::procedures::organization_namespace_id,
                ::aps_procedure_templates::procedures::organization_id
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
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_id,
                ::aps_procedure_templates::procedure_template_slots::role_id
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
                ::aps_procedure_assets::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_procedure_assets::asset_model_ancestors::descendant_model_id,
                ::aps_procedure_assets::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_procedure_assets::asset_model_ancestors::ancestor_model_id,
                ::aps_procedure_assets::asset_model_ancestors::organization_namespace_id,
                ::aps_procedure_assets::asset_model_ancestors::organization_id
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
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id,
                ::aps_procedure_templates::procedures::parent_procedure_namespace_id,
                ::aps_procedure_templates::procedures::parent_procedure_id,
                ::aps_procedure_templates::procedures::organization_namespace_id,
                ::aps_procedure_templates::procedures::organization_id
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
                ::aps_procedure_templates::procedures::organization_namespace_id,
                ::aps_procedure_templates::procedures::organization_id,
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id,
                ::aps_procedure_templates::procedures::archived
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
        ::aps_procedure_assets::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_assets,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_assets, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_assets,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_assets,
        ::aps_procedure_templates::procedures
    );
}
pub use procedure_assets_model::*;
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
                ::aps_procedure_assets::asset_model_ancestors::descendant_model_namespace_id,
                ::aps_procedure_assets::asset_model_ancestors::descendant_model_id,
                ::aps_procedure_assets::asset_model_ancestors::ancestor_model_namespace_id,
                ::aps_procedure_assets::asset_model_ancestors::ancestor_model_id,
                ::aps_procedure_assets::asset_model_ancestors::organization_namespace_id,
                ::aps_procedure_assets::asset_model_ancestors::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (child_role_id, parent_role_id),
            (
                ::aps_procedure_assets::slot_role_pairs::child_role_id,
                ::aps_procedure_assets::slot_role_pairs::parent_role_id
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
        pub fn slot_role_pair_key(&self) -> ::aps_procedure_assets::SlotRolePairKey {
            ::aps_procedure_assets::SlotRolePairKey {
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
            key: ::aps_procedure_assets::SlotRolePairKey,
        ) -> &mut Self;
        /// Sets `child_role_id`, `parent_role_id` from `key`.
        #[inline]
        #[must_use]
        fn slot_role_pair_key(mut self, key: ::aps_procedure_assets::SlotRolePairKey) -> Self {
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
            key: ::aps_procedure_assets::SlotRolePairKey,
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
        ::aps_procedure_assets::asset_model_ancestors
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
        ::aps_procedure_assets::slot_role_pairs
    );
}
pub use procedure_template_slot_bindings_model::*;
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
