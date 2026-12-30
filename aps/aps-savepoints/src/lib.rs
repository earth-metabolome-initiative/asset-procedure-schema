#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_savepoints;
pub mod proposals_model {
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
    /// Order of the frozen copies submitted for review under a submission, the
    /// highest numbered being the one under review.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (submission_namespace_id, submission_id, fork_namespace_id, fork_id),
            (
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::parent_namespace_id,
                ::aps_resources::resources::parent_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (savepoint_namespace_id, savepoint_id, fork_namespace_id, fork_id),
            (
                ::aps_savepoints::savepoints::namespace_id,
                ::aps_savepoints::savepoints::id,
                ::aps_savepoints::savepoints::fork_namespace_id,
                ::aps_savepoints::savepoints::fork_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Proposal
    ))]
    #[diesel(table_name = proposals)]
    pub struct Proposal {
        /// Namespace of the proposal resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the proposal resource within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Resource category of the proposal, always `proposal`.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of the submission the proposal sits under.
        #[same_as(aps_resources::resources::parent_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        submission_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the submission the proposal sits under.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        submission_id: ::rosetta_uuid::Uuid,
        /// Namespace of the fork the submission sits under.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fork_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the fork the submission sits under.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fork_id: ::rosetta_uuid::Uuid,
        /// Position of the proposal among its submission's proposals, starting
        /// at one.
        number: i64,
        /// Namespace of the savepoint the proposal was taken against.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        savepoint_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the savepoint the proposal was taken against.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        savepoint_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        proposals::submission_namespace_id,
        proposals::submission_id,
        proposals::number
    );
    impl ::diesel_builders::ValidateColumn<proposals::number>
        for <proposals::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if number <= &0i64 {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::proposals::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::proposals::number::NAME,
                    0f64,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Proposal {
        fn get_column_ref(
            &self,
        ) -> &<proposals::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Proposal {
        fn get_column_ref(&self) -> &<proposals::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Proposal {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProposalKey {
            ProposalKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `proposals`.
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
    pub struct ProposalKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `proposals` row from one key on its builder.
    pub trait SetProposalKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProposalKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProposalKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProposalKey for T
    where
        T: ::diesel::associations::HasTable<Table = proposals::table>
            + ::diesel_builders::SetColumn<proposals::namespace_id>
            + ::diesel_builders::SetColumn<proposals::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProposalKey) -> &mut Self {
            ::diesel_builders::SetColumn::<proposals::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<proposals::id>::set_column(self, key.id);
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
    impl From<ProposalKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ProposalKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProposalKey> for (proposals::namespace_id, proposals::id) {
        type Output =
            <(proposals::namespace_id, proposals::id) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ProposalKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(proposals, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(proposals, ::aps_savepoints::savepoints);
}
pub use proposals_model::*;
pub mod savepoints_model {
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
    /// Order of the base savepoints frozen for a fork, the highest numbered
    /// being its base.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Savepoint
    ))]
    #[diesel(table_name = savepoints)]
    pub struct Savepoint {
        /// Namespace of the savepoint resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the savepoint resource within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Resource category of the savepoint, always `savepoint`.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of the fork the savepoint sits under.
        #[same_as(aps_resources::resources::parent_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fork_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the fork the savepoint sits under.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        fork_id: ::rosetta_uuid::Uuid,
        /// Position of the savepoint among its fork's savepoints, starting at
        /// one.
        number: i64,
    }
    ::diesel_builders::prelude::unique_index!(
        savepoints::fork_namespace_id,
        savepoints::fork_id,
        savepoints::number
    );
    ::diesel_builders::prelude::unique_index!(
        savepoints::namespace_id,
        savepoints::id,
        savepoints::fork_namespace_id,
        savepoints::fork_id
    );
    impl ::diesel_builders::ValidateColumn<savepoints::number>
        for <savepoints::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if number <= &0i64 {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::savepoints::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::savepoints::number::NAME,
                    0f64,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Savepoint {
        fn get_column_ref(
            &self,
        ) -> &<savepoints::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Savepoint {
        fn get_column_ref(
            &self,
        ) -> &<savepoints::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Savepoint {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> SavepointKey {
            SavepointKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `savepoints`.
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
    pub struct SavepointKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `savepoints` row from one key on its builder.
    pub trait SetSavepointKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SavepointKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: SavepointKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetSavepointKey for T
    where
        T: ::diesel::associations::HasTable<Table = savepoints::table>
            + ::diesel_builders::SetColumn<savepoints::namespace_id>
            + ::diesel_builders::SetColumn<savepoints::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: SavepointKey) -> &mut Self {
            ::diesel_builders::SetColumn::<savepoints::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<savepoints::id>::set_column(self, key.id);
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
    impl From<SavepointKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: SavepointKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<SavepointKey>
        for (savepoints::namespace_id, savepoints::id)
    {
        type Output =
            <(savepoints::namespace_id, savepoints::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: SavepointKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(savepoints, ::aps_resources::resources);
}
pub use savepoints_model::*;
