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
    #[diesel(belongs_to(aps_procedures::ProcedureStatus, foreign_key = status_id))]
    #[diesel(primary_key(
        contained_binding_namespace_id,
        contained_binding_id,
        holder_binding_namespace_id,
        holder_binding_id,
        kind_id
    ))]
    #[table_model(foreign_key((kind_id), (::aps_assets::asset_move_kinds::id)))]
    #[table_model(foreign_key((status_id), (::aps_procedures::procedure_statuses::id)))]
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_moves,
        ::aps_procedures::procedure_statuses
    );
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        assets,
        aps_procedure_templates::asset_model_ancestors
    );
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
                ::aps_physical_asset_models::container_compatibility_rules::namespace_id,
                ::aps_physical_asset_models::container_compatibility_rules::id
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
        ::aps_physical_asset_models::container_compatibility_rules
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_occupancies,
        ::aps_assets::procedure_assets
    );
}
pub use container_occupancies_model::*;
pub mod containers_model {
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
    /// Physical containers tracked in inventory and execution contexts.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_assets::assets,
        aps_assets::physical_assets
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_assets::physical_assets::namespace_id,
                ::aps_assets::physical_assets::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                container_model_namespace_id,
                container_model_id,
                container_model_organization_namespace_id,
                container_model_organization_id
            ),
            (
                ::aps_physical_asset_models::container_models::namespace_id,
                ::aps_physical_asset_models::container_models::id,
                ::aps_physical_asset_models::container_models::organization_namespace_id,
                ::aps_physical_asset_models::container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                container_model_namespace_id,
                container_model_id,
                container_model_archived,
                container_model_organization_namespace_id,
                container_model_organization_id
            ),
            (
                ::aps_physical_asset_models::container_models::namespace_id,
                ::aps_physical_asset_models::container_models::id,
                ::aps_physical_asset_models::container_models::archived,
                ::aps_physical_asset_models::container_models::organization_namespace_id,
                ::aps_physical_asset_models::container_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = containers)]
    pub struct Container {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable asset identifier inherited from `physical_assets`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_assets::physical_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_assets::physical_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_model_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Container model instantiated by this physical container.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `container_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        container_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        container_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for Container {
        fn get_column_ref(
            &self,
        ) -> &<containers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for Container {
        fn get_column_ref(
            &self,
        ) -> &<containers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for Container {
        fn get_column_ref(
            &self,
        ) -> &<containers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for Container {
        fn get_column_ref(
            &self,
        ) -> &<containers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Container {
        fn get_column_ref(
            &self,
        ) -> &<containers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Container {
        fn get_column_ref(
            &self,
        ) -> &<containers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Container {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerKey {
            ContainerKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `containers`.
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
    pub struct ContainerKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `containers` row from one key on its builder.
    pub trait SetContainerKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerKey for T
    where
        T: ::diesel::associations::HasTable<Table = containers::table>
            + ::diesel_builders::SetColumn<containers::namespace_id>
            + ::diesel_builders::SetColumn<containers::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerKey) -> &mut Self {
            ::diesel_builders::SetColumn::<containers::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<containers::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::assets::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::physical_assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::physical_assets::id>::set_column(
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
    /// Checks and sets the primary key of a `containers` row from one key on
    /// its builder.
    pub trait TrySetContainerKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ContainerKey,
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
            key: ContainerKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetContainerKey for T
    where
        T: ::diesel::associations::HasTable<Table = containers::table>
            + ::diesel_builders::TrySetColumn<containers::namespace_id>
            + ::diesel_builders::TrySetColumn<containers::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<containers::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<containers::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::assets::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_assets::assets::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_assets::physical_assets::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::physical_assets::id>>::Error,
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
            key: ContainerKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<containers::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<containers::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::physical_assets::id>::try_set_column(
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
    impl From<ContainerKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: ContainerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: ContainerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ContainerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerKey>
        for (containers::namespace_id, containers::id)
    {
        type Output =
            <(containers::namespace_id, containers::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: ContainerKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(containers, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        containers,
        ::aps_physical_asset_models::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(containers, ::aps_assets::physical_assets);
    ::diesel::allow_tables_to_appear_in_same_query!(containers, ::aps_resources::resources);
}
pub use containers_model::*;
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
pub mod panel_models_model {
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
    /// Catalog of panel model definitions.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_resources::asset_models,
        aps_physical_asset_models::physical_asset_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = panel_models)]
    pub struct PanelModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from physical_asset_models.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_physical_asset_models::physical_asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        panel_models::namespace_id,
        panel_models::id,
        panel_models::organization_namespace_id,
        panel_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        panel_models::namespace_id,
        panel_models::id,
        panel_models::archived,
        panel_models::organization_namespace_id,
        panel_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for PanelModel {
        fn get_column_ref(
            &self,
        ) -> &<panel_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for PanelModel {
        fn get_column_ref(
            &self,
        ) -> &<panel_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for PanelModel
    {
        fn get_column_ref(
            &self,
        ) -> &<panel_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for PanelModel
    {
        fn get_column_ref(
            &self,
        ) -> &<panel_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PanelModel {
        fn get_column_ref(
            &self,
        ) -> &<panel_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PanelModel {
        fn get_column_ref(
            &self,
        ) -> &<panel_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PanelModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PanelModelKey {
            PanelModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `panel_models`.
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
    pub struct PanelModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `panel_models` row from one key on its
    /// builder.
    pub trait SetPanelModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PanelModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PanelModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPanelModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = panel_models::table>
            + ::diesel_builders::SetColumn<panel_models::namespace_id>
            + ::diesel_builders::SetColumn<panel_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PanelModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<panel_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<panel_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
            >::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `panel_models` row from one key on
    /// its builder.
    pub trait TrySetPanelModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PanelModelKey,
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
            key: PanelModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPanelModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = panel_models::table>
            + ::diesel_builders::TrySetColumn<panel_models::namespace_id>
            + ::diesel_builders::TrySetColumn<panel_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<panel_models::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<panel_models::id>>::Error>,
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
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_physical_asset_models::physical_asset_models::id,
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
            key: PanelModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<panel_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<panel_models::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::asset_models::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_physical_asset_models::physical_asset_models::id,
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
    impl From<PanelModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: PanelModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PanelModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: PanelModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PanelModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PanelModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PanelModelKey>
        for (panel_models::namespace_id, panel_models::id)
    {
        type Output = <(
            panel_models::namespace_id,
            panel_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PanelModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `panel_models` the procedure runner renders.
    pub const PANEL_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "panel_models",
            asset_table_name: "panels",
            model_column: "panel_model_id",
            required: &[
                procedure_like::shape::ColumnShape {
                    name: "organization_namespace_id",
                    label: "Namespace of `organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: "Organization containing this resource.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "panel_model_namespace_id",
                    label: "Namespace of `panel_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "panel_model_id",
                    label: "Panel model instantiated by this physical asset.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "panel_model_organization_namespace_id",
                    label: "Namespace of `panel_model_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "panel_model_organization_id",
                    label: "connetto organization owning the row named by `panel_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(panel_models, ::aps_resources::asset_models);
    ::diesel::allow_tables_to_appear_in_same_query!(
        panel_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(panel_models, ::aps_resources::resources);
}
pub use panel_models_model::*;
pub mod panels_model {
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
    /// Physical panels tracked in APS inventory.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_assets::assets,
        aps_assets::physical_assets
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_assets::physical_assets::namespace_id,
                ::aps_assets::physical_assets::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                panel_model_namespace_id,
                panel_model_id,
                panel_model_organization_namespace_id,
                panel_model_organization_id
            ),
            (
                ::aps_assets::panel_models::namespace_id,
                ::aps_assets::panel_models::id,
                ::aps_assets::panel_models::organization_namespace_id,
                ::aps_assets::panel_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                panel_model_namespace_id,
                panel_model_id,
                panel_model_archived,
                panel_model_organization_namespace_id,
                panel_model_organization_id
            ),
            (
                ::aps_assets::panel_models::namespace_id,
                ::aps_assets::panel_models::id,
                ::aps_assets::panel_models::archived,
                ::aps_assets::panel_models::organization_namespace_id,
                ::aps_assets::panel_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = panels)]
    pub struct Panel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable asset identifier inherited from physical_assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_assets::physical_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_assets::physical_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `panel_model_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        panel_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Panel model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        panel_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `panel_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        panel_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `panel_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        panel_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `panel_model_id`.
        #[table_model(database_default)]
        #[infallible]
        panel_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for Panel {
        fn get_column_ref(
            &self,
        ) -> &<panels::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for Panel {
        fn get_column_ref(&self) -> &<panels::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for Panel {
        fn get_column_ref(
            &self,
        ) -> &<panels::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for Panel {
        fn get_column_ref(&self) -> &<panels::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Panel {
        fn get_column_ref(
            &self,
        ) -> &<panels::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Panel {
        fn get_column_ref(&self) -> &<panels::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Panel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PanelKey {
            PanelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `panels`.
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
    pub struct PanelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `panels` row from one key on its builder.
    pub trait SetPanelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PanelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PanelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPanelKey for T
    where
        T: ::diesel::associations::HasTable<Table = panels::table>
            + ::diesel_builders::SetColumn<panels::namespace_id>
            + ::diesel_builders::SetColumn<panels::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PanelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<panels::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<panels::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::assets::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::physical_assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::physical_assets::id>::set_column(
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
    /// Checks and sets the primary key of a `panels` row from one key on its
    /// builder.
    pub trait TrySetPanelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PanelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(mut self, key: PanelKey) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPanelKey for T
    where
        T: ::diesel::associations::HasTable<Table = panels::table>
            + ::diesel_builders::TrySetColumn<panels::namespace_id>
            + ::diesel_builders::TrySetColumn<panels::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<panels::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<panels::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::assets::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_assets::assets::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_assets::physical_assets::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::physical_assets::id>>::Error,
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
            key: PanelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<panels::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<panels::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::physical_assets::id>::try_set_column(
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
    impl From<PanelKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: PanelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PanelKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: PanelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PanelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PanelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PanelKey> for (panels::namespace_id, panels::id) {
        type Output = <(panels::namespace_id, panels::id) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PanelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(panels, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(panels, ::aps_assets::panel_models);
    ::diesel::allow_tables_to_appear_in_same_query!(panels, ::aps_assets::physical_assets);
    ::diesel::allow_tables_to_appear_in_same_query!(panels, ::aps_resources::resources);
}
pub use panels_model::*;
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
pub mod physical_assets_model {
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
    /// Assets that are physical things, each instantiating a physical asset
    /// model.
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
                physical_asset_model_namespace_id,
                physical_asset_model_id,
                physical_asset_model_organization_namespace_id,
                physical_asset_model_organization_id
            ),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id,
                ::aps_physical_asset_models::physical_asset_models::organization_namespace_id,
                ::aps_physical_asset_models::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = physical_assets)]
    pub struct PhysicalAsset {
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
        /// Namespace of `physical_asset_model_id`.
        #[same_as(aps_assets::assets::model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        physical_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the asset, which must be a physical asset model.
        #[same_as(aps_assets::assets::model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        physical_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `physical_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        physical_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `physical_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        physical_asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for PhysicalAsset {
        fn get_column_ref(
            &self,
        ) -> &<physical_assets::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for PhysicalAsset {
        fn get_column_ref(
            &self,
        ) -> &<physical_assets::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PhysicalAsset {
        fn get_column_ref(
            &self,
        ) -> &<physical_assets::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PhysicalAsset {
        fn get_column_ref(
            &self,
        ) -> &<physical_assets::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PhysicalAsset {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PhysicalAssetKey {
            PhysicalAssetKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `physical_assets`.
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
    pub struct PhysicalAssetKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `physical_assets` row from one key on its
    /// builder.
    pub trait SetPhysicalAssetKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PhysicalAssetKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PhysicalAssetKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPhysicalAssetKey for T
    where
        T: ::diesel::associations::HasTable<Table = physical_assets::table>
            + ::diesel_builders::SetColumn<physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PhysicalAssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<physical_assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<physical_assets::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `physical_assets` row from one key
    /// on its builder.
    pub trait TrySetPhysicalAssetKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PhysicalAssetKey,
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
            key: PhysicalAssetKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhysicalAssetKey for T
    where
        T: ::diesel::associations::HasTable<Table = physical_assets::table>
            + ::diesel_builders::TrySetColumn<physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<physical_assets::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<physical_assets::id>>::Error>,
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
            key: PhysicalAssetKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<physical_assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<physical_assets::id>::try_set_column(self, key.id)?;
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
    impl From<PhysicalAssetKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: PhysicalAssetKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhysicalAssetKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PhysicalAssetKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PhysicalAssetKey>
        for (physical_assets::namespace_id, physical_assets::id)
    {
        type Output = <(
            physical_assets::namespace_id,
            physical_assets::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PhysicalAssetKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(physical_assets, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        physical_assets,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(physical_assets, ::aps_resources::resources);
}
pub use physical_assets_model::*;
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
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::procedure_template_namespace_id,
                ::aps_procedures::procedures::procedure_template_id,
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id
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
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::parent_procedure_namespace_id,
                ::aps_procedures::procedures::parent_procedure_id,
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id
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
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::procedure_template_namespace_id,
                ::aps_procedures::procedures::procedure_template_id,
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id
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
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id,
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::archived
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
        ::aps_procedure_templates::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_choices,
        ::aps_procedures::procedures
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
    #[diesel(belongs_to(aps_organizations::User, foreign_key = decided_by_id))]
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
    #[table_model(foreign_key((decided_by_id), (::aps_organizations::users::id)))]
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
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::procedure_template_namespace_id,
                ::aps_procedures::procedures::procedure_template_id,
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id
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
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::parent_procedure_namespace_id,
                ::aps_procedures::procedures::parent_procedure_id,
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id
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
                ::aps_organizations::app_installations::organization_namespace_id,
                ::aps_organizations::app_installations::organization_id,
                ::aps_organizations::app_installations::namespace_id,
                ::aps_organizations::app_installations::id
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
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id,
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::archived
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
        ::aps_organizations::app_installations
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
        ::aps_procedure_templates::procedure_template_steps
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_procedures::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_asset_outcomes,
        ::aps_organizations::users
    );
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
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::procedure_template_namespace_id,
                ::aps_procedures::procedures::procedure_template_id,
                ::aps_procedures::procedures::status_id,
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id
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
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::parent_procedure_namespace_id,
                ::aps_procedures::procedures::parent_procedure_id,
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id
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
                ::aps_procedures::procedures::organization_namespace_id,
                ::aps_procedures::procedures::organization_id,
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id,
                ::aps_procedures::procedures::archived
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
        ::aps_procedure_templates::asset_model_ancestors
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
    ::diesel::allow_tables_to_appear_in_same_query!(procedure_assets, ::aps_procedures::procedures);
}
pub use procedure_assets_model::*;
pub mod volumetric_containers_model {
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
    /// Physical containers whose model explicitly carries volumetric metadata.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_assets::assets,
        aps_assets::physical_assets,
        aps_assets::containers
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_assets::containers::namespace_id, ::aps_assets::containers::id)
        )
    )]
    #[table_model(
        foreign_key(
            (
                volumetric_container_model_namespace_id,
                volumetric_container_model_id,
                volumetric_container_model_organization_namespace_id,
                volumetric_container_model_organization_id
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::organization_namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                volumetric_container_model_namespace_id,
                volumetric_container_model_id,
                volumetric_container_model_archived,
                volumetric_container_model_organization_namespace_id,
                volumetric_container_model_organization_id
            ),
            (
                ::aps_physical_asset_models::volumetric_container_models::namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::id,
                ::aps_physical_asset_models::volumetric_container_models::archived,
                ::aps_physical_asset_models::volumetric_container_models::organization_namespace_id,
                ::aps_physical_asset_models::volumetric_container_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = volumetric_containers)]
    pub struct VolumetricContainer {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable asset identifier inherited from `containers`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_assets::containers::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_assets::containers::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `volumetric_container_model_id`.
        #[same_as(aps_assets::containers::container_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volumetric_container_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Volumetric model instantiated by this container.
        #[same_as(aps_assets::containers::container_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volumetric_container_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `volumetric_container_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volumetric_container_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `volumetric_container_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volumetric_container_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::containers::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `volumetric_container_model_id`.
        #[table_model(database_default)]
        #[infallible]
        volumetric_container_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for VolumetricContainer {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_containers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for VolumetricContainer {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_containers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::containers::namespace_id> for VolumetricContainer {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_containers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::containers::id> for VolumetricContainer {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_containers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id>
        for VolumetricContainer
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_containers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for VolumetricContainer {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_containers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for VolumetricContainer {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_containers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for VolumetricContainer {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_containers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl VolumetricContainer {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> VolumetricContainerKey {
            VolumetricContainerKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `volumetric_containers`.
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
    pub struct VolumetricContainerKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `volumetric_containers` row from one key on
    /// its builder.
    pub trait SetVolumetricContainerKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: VolumetricContainerKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: VolumetricContainerKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetVolumetricContainerKey for T
    where
        T: ::diesel::associations::HasTable<Table = volumetric_containers::table>
            + ::diesel_builders::SetColumn<volumetric_containers::namespace_id>
            + ::diesel_builders::SetColumn<volumetric_containers::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::containers::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::containers::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: VolumetricContainerKey) -> &mut Self {
            ::diesel_builders::SetColumn::<volumetric_containers::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<volumetric_containers::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::assets::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::containers::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::containers::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_assets::physical_assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_assets::physical_assets::id>::set_column(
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
    /// Checks and sets the primary key of a `volumetric_containers` row from
    /// one key on its builder.
    pub trait TrySetVolumetricContainerKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: VolumetricContainerKey,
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
            key: VolumetricContainerKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetVolumetricContainerKey for T
    where
        T: ::diesel::associations::HasTable<Table = volumetric_containers::table>
            + ::diesel_builders::TrySetColumn<volumetric_containers::namespace_id>
            + ::diesel_builders::TrySetColumn<volumetric_containers::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::containers::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::containers::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<volumetric_containers::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<volumetric_containers::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::assets::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_assets::assets::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::containers::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_assets::containers::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_assets::physical_assets::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_assets::physical_assets::id>>::Error,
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
            key: VolumetricContainerKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<volumetric_containers::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<volumetric_containers::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<::aps_assets::assets::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::containers::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::containers::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_assets::physical_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_assets::physical_assets::id>::try_set_column(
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
    impl From<VolumetricContainerKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: VolumetricContainerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumetricContainerKey> for ::aps_assets::ContainerKey {
        #[inline]
        fn from(key: VolumetricContainerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumetricContainerKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: VolumetricContainerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumetricContainerKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: VolumetricContainerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<VolumetricContainerKey>
        for (volumetric_containers::namespace_id, volumetric_containers::id)
    {
        type Output = <(
            volumetric_containers::namespace_id,
            volumetric_containers::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: VolumetricContainerKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(volumetric_containers, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_containers,
        ::aps_assets::containers
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_containers,
        ::aps_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_containers,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_containers,
        ::aps_physical_asset_models::volumetric_container_models
    );
}
pub use volumetric_containers_model::*;
