#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_procedure_assets;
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
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_procedure_assets::AssetMoveKind, foreign_key = kind_id))]
    #[diesel(belongs_to(aps_users::ProcedureStatus, foreign_key = status_id))]
    #[diesel(primary_key(
        contained_binding_namespace_id,
        contained_binding_id,
        holder_binding_namespace_id,
        holder_binding_id,
        kind_id
    ))]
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
    #[table_model(
        foreign_key((kind_id), (::aps_procedure_assets::asset_move_kinds::id))
    )]
    #[table_model(
        foreign_key(
            (asset_namespace_id, asset_id),
            (::aps_resources::assets::namespace_id, ::aps_resources::assets::id)
        )
    )]
    #[table_model(
        foreign_key(
            (container_namespace_id, container_id),
            (::aps_resources::assets::namespace_id, ::aps_resources::assets::id)
        )
    )]
    #[table_model(foreign_key((status_id), (::aps_users::procedure_statuses::id)))]
    #[diesel(table_name = asset_moves)]
    pub struct AssetMove {
        /// Namespace of `contained_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the moving asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `holder_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the container.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_id: ::rosetta_uuid::Uuid,
        /// How the asset moves.
        #[infallible]
        kind_id: String,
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
        /// Procedure binding both assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        procedure_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Moving asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_namespace_id: ::rosetta_uuid::Uuid,
        /// Container.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_id: ::rosetta_uuid::Uuid,
        /// Status of the procedure.
        #[infallible]
        status_id: String,
        /// When the procedure started.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        started_at: Option<::rosetta_utc::TimestampUTC>,
        /// When the procedure ended, the time a completed placement's asset
        /// enters its container.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        ended_at: Option<::rosetta_utc::TimestampUTC>,
    }
    impl ::diesel_builders::ValidateColumn<asset_moves::started_at>
        for <asset_moves::table as ::diesel_builders::TableExt>::NewValues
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
                    <crate::asset_moves::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::asset_moves::started_at::NAME],
                    "started_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<asset_moves::ended_at>
        for <asset_moves::table as ::diesel_builders::TableExt>::NewValues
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
                    <crate::asset_moves::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::asset_moves::ended_at::NAME],
                    "ended_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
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
        pub fn asset_key(&self) -> ::aps_resources::AssetKey {
            ::aps_resources::AssetKey { namespace_id: self.asset_namespace_id, id: self.asset_id }
        }
        /// Returns the key of the `assets` row that foreign key `asset_moves
        /// (container_namespace_id, container_id) REFERENCES assets
        /// (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn container_key(&self) -> ::aps_resources::AssetKey {
            ::aps_resources::AssetKey {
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
    /// Checks and sets the primary key of a `asset_moves` row from one key on
    /// its builder.
    pub trait TrySetAssetMoveKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AssetMoveKey,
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
            key: AssetMoveKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetMoveKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_moves::table>
            + ::diesel_builders::TrySetColumn<asset_moves::contained_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_moves::contained_binding_id>
            + ::diesel_builders::TrySetColumn<asset_moves::holder_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_moves::holder_binding_id>
            + ::diesel_builders::TrySetColumn<asset_moves::kind_id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_moves::contained_binding_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<asset_moves::contained_binding_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    asset_moves::holder_binding_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_moves::holder_binding_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_moves::kind_id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: AssetMoveKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                asset_moves::contained_binding_namespace_id,
            >::try_set_column(self, key.contained_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<asset_moves::contained_binding_id>::try_set_column(
                self,
                key.contained_binding_id,
            )?;
            ::diesel_builders::TrySetColumn::<
                asset_moves::holder_binding_namespace_id,
            >::try_set_column(self, key.holder_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<asset_moves::holder_binding_id>::try_set_column(
                self,
                key.holder_binding_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_moves::kind_id>::try_set_column(
                self,
                key.kind_id,
            )?;
            Ok(self)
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
        fn asset_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self;
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_key(mut self, key: ::aps_resources::AssetKey) -> Self {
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
        fn asset_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_moves::asset_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::asset_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `asset_namespace_id, asset_id` columns of a
    /// `asset_moves` row from one key on its builder.
    pub trait TrySetAssetMoveAssetKey: Sized {
        /// Checks and sets `asset_namespace_id`, `asset_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_asset_key_ref(
            &mut self,
            key: ::aps_resources::AssetKey,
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
            key: ::aps_resources::AssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_asset_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetMoveAssetKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_moves::asset_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_moves::asset_id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_moves::asset_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_moves::asset_id>>::Error>,
    {
        #[inline]
        fn try_asset_key_ref(
            &mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_moves::asset_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_moves::asset_id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `container_namespace_id, container_id` columns of a
    /// `asset_moves` row from one key on its builder.
    pub trait SetAssetMoveContainerKey: Sized {
        /// Sets `container_namespace_id`, `container_id` from `key`.
        fn container_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self;
        /// Sets `container_namespace_id`, `container_id` from `key`.
        #[inline]
        #[must_use]
        fn container_key(mut self, key: ::aps_resources::AssetKey) -> Self {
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
        fn container_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_moves::container_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_moves::container_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `container_namespace_id, container_id` columns of a
    /// `asset_moves` row from one key on its builder.
    pub trait TrySetAssetMoveContainerKey: Sized {
        /// Checks and sets `container_namespace_id`, `container_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_container_key_ref(
            &mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `container_namespace_id`, `container_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_container_key(
            mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_container_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetMoveContainerKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_moves::container_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_moves::container_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<asset_moves::container_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_moves::container_id>>::Error>,
    {
        #[inline]
        fn try_container_key_ref(
            &mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_moves::container_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_moves::container_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_moves,
        ::aps_procedure_assets::asset_move_kinds
    );
    ::diesel::allow_tables_to_appear_in_same_query!(asset_moves, ::aps_resources::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_moves,
        ::aps_procedure_assets::procedure_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(asset_moves, ::aps_users::procedure_statuses);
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
            (::aps_resources::assets::namespace_id, ::aps_resources::assets::id)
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
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        started_at: Option<::rosetta_utc::TimestampUTC>,
        /// When the procedure ended.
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
    impl ::diesel_builders::ValidateColumn<asset_uses::started_at>
        for <asset_uses::table as ::diesel_builders::TableExt>::NewValues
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
                    <crate::asset_uses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::asset_uses::started_at::NAME],
                    "started_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<asset_uses::ended_at>
        for <asset_uses::table as ::diesel_builders::TableExt>::NewValues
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
                    <crate::asset_uses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::asset_uses::ended_at::NAME],
                    "ended_at <= (now() + '00:05:00'::INTERVAL)",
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
        pub fn asset_key(&self) -> ::aps_resources::AssetKey {
            ::aps_resources::AssetKey { namespace_id: self.asset_namespace_id, id: self.asset_id }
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
        fn asset_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self;
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_key(mut self, key: ::aps_resources::AssetKey) -> Self {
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
        fn asset_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self {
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
            key: ::aps_resources::AssetKey,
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
            key: ::aps_resources::AssetKey,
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
            key: ::aps_resources::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_uses::asset_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_uses::asset_id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_uses, ::aps_resources::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_uses,
        ::aps_procedure_assets::procedure_assets
    );
}
pub use asset_uses_model::*;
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
    #[table_model(error = ::validation_errors::ValidationError)]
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
    #[table_model(
        foreign_key(
            (rule_namespace_id, rule_id),
            (
                ::aps_physical_asset_models::container_compatibility_rules::namespace_id,
                ::aps_physical_asset_models::container_compatibility_rules::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (container_namespace_id, container_id),
            (::aps_resources::assets::namespace_id, ::aps_resources::assets::id)
        )
    )]
    #[diesel(table_name = container_occupancies)]
    pub struct ContainerOccupancy {
        /// Namespace of `contained_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the placed asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `holder_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the container.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `rule_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_namespace_id: ::rosetta_uuid::Uuid,
        /// Rule the placed asset counts against.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rule_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the placement.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_namespace_id: ::rosetta_uuid::Uuid,
        /// Container.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_id: ::rosetta_uuid::Uuid,
        /// When the placement completed.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        entered_at: ::rosetta_utc::TimestampUTC,
    }
    impl ::diesel_builders::ValidateColumn<container_occupancies::entered_at>
        for <container_occupancies::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(entered_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *entered_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::container_occupancies::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::container_occupancies::entered_at::NAME],
                        "entered_at <= (now() + '00:05:00'::INTERVAL)",
                    ),
                );
            }
            Ok(())
        }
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
        pub fn rule_key(&self) -> ::aps_physical_asset_models::ContainerCompatibilityRuleKey {
            ::aps_physical_asset_models::ContainerCompatibilityRuleKey {
                namespace_id: self.rule_namespace_id,
                id: self.rule_id,
            }
        }
        /// Returns the key of the `assets` row that foreign key
        /// `container_occupancies (container_namespace_id, container_id)
        /// REFERENCES assets (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn container_key(&self) -> ::aps_resources::AssetKey {
            ::aps_resources::AssetKey {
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
    /// Checks and sets the primary key of a `container_occupancies` row from
    /// one key on its builder.
    pub trait TrySetContainerOccupancyKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerOccupancyKey,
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
            key: ContainerOccupancyKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerOccupancyKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_occupancies::table>
            + ::diesel_builders::TrySetColumn<container_occupancies::contained_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::contained_binding_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::holder_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::holder_binding_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::rule_namespace_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::rule_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_occupancies::contained_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_occupancies::contained_binding_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_occupancies::holder_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_occupancies::holder_binding_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_occupancies::rule_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<container_occupancies::rule_id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ContainerOccupancyKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_occupancies::contained_binding_namespace_id,
            >::try_set_column(self, key.contained_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_occupancies::contained_binding_id,
            >::try_set_column(self, key.contained_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                container_occupancies::holder_binding_namespace_id,
            >::try_set_column(self, key.holder_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                container_occupancies::holder_binding_id,
            >::try_set_column(self, key.holder_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                container_occupancies::rule_namespace_id,
            >::try_set_column(self, key.rule_namespace_id)?;
            ::diesel_builders::TrySetColumn::<container_occupancies::rule_id>::try_set_column(
                self,
                key.rule_id,
            )?;
            Ok(self)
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
            key: ::aps_physical_asset_models::ContainerCompatibilityRuleKey,
        ) -> &mut Self;
        /// Sets `rule_namespace_id`, `rule_id` from `key`.
        #[inline]
        #[must_use]
        fn rule_key(
            mut self,
            key: ::aps_physical_asset_models::ContainerCompatibilityRuleKey,
        ) -> Self {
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
            key: ::aps_physical_asset_models::ContainerCompatibilityRuleKey,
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
    /// Checks and sets the `rule_namespace_id, rule_id` columns of a
    /// `container_occupancies` row from one key on its builder.
    pub trait TrySetContainerOccupancyRuleKey: Sized {
        /// Checks and sets `rule_namespace_id`, `rule_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_rule_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::ContainerCompatibilityRuleKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `rule_namespace_id`, `rule_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_rule_key(
            mut self,
            key: ::aps_physical_asset_models::ContainerCompatibilityRuleKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_rule_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerOccupancyRuleKey for T
    where
        T: ::diesel_builders::TrySetColumn<container_occupancies::rule_namespace_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::rule_id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    container_occupancies::rule_namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<container_occupancies::rule_id>>::Error>,
    {
        #[inline]
        fn try_rule_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::ContainerCompatibilityRuleKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_occupancies::rule_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<container_occupancies::rule_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    /// Sets the `container_namespace_id, container_id` columns of a
    /// `container_occupancies` row from one key on its builder.
    pub trait SetContainerOccupancyContainerKey: Sized {
        /// Sets `container_namespace_id`, `container_id` from `key`.
        fn container_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self;
        /// Sets `container_namespace_id`, `container_id` from `key`.
        #[inline]
        #[must_use]
        fn container_key(mut self, key: ::aps_resources::AssetKey) -> Self {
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
        fn container_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                container_occupancies::container_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<container_occupancies::container_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Checks and sets the `container_namespace_id, container_id` columns of a
    /// `container_occupancies` row from one key on its builder.
    pub trait TrySetContainerOccupancyContainerKey: Sized {
        /// Checks and sets `container_namespace_id`, `container_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_container_key_ref(
            &mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `container_namespace_id`, `container_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_container_key(
            mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_container_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerOccupancyContainerKey for T
    where
        T: ::diesel_builders::TrySetColumn<container_occupancies::container_namespace_id>
            + ::diesel_builders::TrySetColumn<container_occupancies::container_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                container_occupancies::container_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<container_occupancies::container_id>>::Error,
        >,
    {
        #[inline]
        fn try_container_key_ref(
            &mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                container_occupancies::container_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<container_occupancies::container_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(container_occupancies, ::aps_resources::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_occupancies,
        ::aps_physical_asset_models::container_compatibility_rules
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
    #[table_model(error = ::validation_errors::ValidationError)]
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
    #[table_model(
        foreign_key(
            (container_namespace_id, container_id),
            (::aps_resources::assets::namespace_id, ::aps_resources::assets::id)
        )
    )]
    #[diesel(table_name = move_exits)]
    pub struct MoveExit {
        /// Namespace of `contained_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the placed asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        contained_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `holder_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding of the container.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        holder_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `removal_binding_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        removal_binding_namespace_id: ::rosetta_uuid::Uuid,
        /// Binding through which the removal took the asset out.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        removal_binding_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the placement.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_namespace_id: ::rosetta_uuid::Uuid,
        /// Container the asset left.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_id: ::rosetta_uuid::Uuid,
        /// Namespace of `removal_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        removal_procedure_namespace_id: ::rosetta_uuid::Uuid,
        /// Procedure that took the asset out.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        removal_procedure_id: ::rosetta_uuid::Uuid,
        /// When the removal started.
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        left_at: ::rosetta_utc::TimestampUTC,
    }
    impl ::diesel_builders::ValidateColumn<move_exits::left_at>
        for <move_exits::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(left_at: &::rosetta_utc::TimestampUTC) -> Result<(), Self::Error> {
            use diesel::Column;
            if *left_at
                > ::rosetta_utc::TimestampUTC::from(
                    *::rosetta_utc::TimestampUTC::now() + ::core::time::Duration::from_secs(300),
                )
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::move_exits::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::move_exits::left_at::NAME],
                    "left_at <= (now() + '00:05:00'::INTERVAL)",
                ));
            }
            Ok(())
        }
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
        pub fn container_key(&self) -> ::aps_resources::AssetKey {
            ::aps_resources::AssetKey {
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
    /// Checks and sets the primary key of a `move_exits` row from one key on
    /// its builder.
    pub trait TrySetMoveExitKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: MoveExitKey,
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
            key: MoveExitKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetMoveExitKey for T
    where
        T: ::diesel::associations::HasTable<Table = move_exits::table>
            + ::diesel_builders::TrySetColumn<move_exits::contained_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<move_exits::contained_binding_id>
            + ::diesel_builders::TrySetColumn<move_exits::holder_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<move_exits::holder_binding_id>
            + ::diesel_builders::TrySetColumn<move_exits::removal_binding_namespace_id>
            + ::diesel_builders::TrySetColumn<move_exits::removal_binding_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                move_exits::contained_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                move_exits::contained_binding_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                move_exits::holder_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                move_exits::holder_binding_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                move_exits::removal_binding_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                move_exits::removal_binding_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: MoveExitKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                move_exits::contained_binding_namespace_id,
            >::try_set_column(self, key.contained_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                move_exits::contained_binding_id,
            >::try_set_column(self, key.contained_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                move_exits::holder_binding_namespace_id,
            >::try_set_column(self, key.holder_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                move_exits::holder_binding_id,
            >::try_set_column(self, key.holder_binding_id)?;
            ::diesel_builders::TrySetColumn::<
                move_exits::removal_binding_namespace_id,
            >::try_set_column(self, key.removal_binding_namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                move_exits::removal_binding_id,
            >::try_set_column(self, key.removal_binding_id)?;
            Ok(self)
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
        fn container_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self;
        /// Sets `container_namespace_id`, `container_id` from `key`.
        #[inline]
        #[must_use]
        fn container_key(mut self, key: ::aps_resources::AssetKey) -> Self {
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
        fn container_key_ref(&mut self, key: ::aps_resources::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<move_exits::container_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<move_exits::container_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `container_namespace_id, container_id` columns of a
    /// `move_exits` row from one key on its builder.
    pub trait TrySetMoveExitContainerKey: Sized {
        /// Checks and sets `container_namespace_id`, `container_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_container_key_ref(
            &mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `container_namespace_id`, `container_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_container_key(
            mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_container_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetMoveExitContainerKey for T
    where
        T: ::diesel_builders::TrySetColumn<move_exits::container_namespace_id>
            + ::diesel_builders::TrySetColumn<move_exits::container_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<move_exits::container_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<move_exits::container_id>>::Error>,
    {
        #[inline]
        fn try_container_key_ref(
            &mut self,
            key: ::aps_resources::AssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<move_exits::container_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<move_exits::container_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(move_exits, ::aps_resources::assets);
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
                organization_namespace_id,
                organization_id,
                procedure_namespace_id,
                procedure_id,
                archived
            ),
            (
                ::aps_users::procedures::organization_namespace_id,
                ::aps_users::procedures::organization_id,
                ::aps_users::procedures::namespace_id,
                ::aps_users::procedures::id,
                ::aps_users::procedures::archived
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
                status_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_users::procedures::namespace_id,
                ::aps_users::procedures::id,
                ::aps_users::procedures::procedure_template_namespace_id,
                ::aps_users::procedures::procedure_template_id,
                ::aps_users::procedures::status_id,
                ::aps_users::procedures::organization_namespace_id,
                ::aps_users::procedures::organization_id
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
                ::aps_users::procedures::namespace_id,
                ::aps_users::procedures::id,
                ::aps_users::procedures::parent_procedure_namespace_id,
                ::aps_users::procedures::parent_procedure_id,
                ::aps_users::procedures::organization_namespace_id,
                ::aps_users::procedures::organization_id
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
                asset_namespace_id,
                asset_id,
                asset_model_namespace_id,
                asset_model_id,
                asset_organization_namespace_id,
                asset_organization_id
            ),
            (
                ::aps_resources::assets::namespace_id,
                ::aps_resources::assets::id,
                ::aps_resources::assets::model_namespace_id,
                ::aps_resources::assets::model_id,
                ::aps_resources::assets::organization_namespace_id,
                ::aps_resources::assets::organization_id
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
                ::aps_resources::assets::namespace_id,
                ::aps_resources::assets::id,
                ::aps_resources::assets::archived,
                ::aps_resources::assets::organization_namespace_id,
                ::aps_resources::assets::organization_id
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
            if let (Some(asset_id), Some(asset_organization_namespace_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_organization_namespace_id,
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
            if let (Some(asset_id), Some(asset_organization_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    procedure_assets::asset_organization_id,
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
        ::aps_procedure_templates::asset_model_ancestors
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_assets,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_assets, ::aps_resources::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_assets,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_assets, ::aps_users::procedures);
}
pub use procedure_assets_model::*;
