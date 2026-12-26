#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_connetto_file_manifests;
pub mod connetto_file_manifest_chunks_model {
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
    /// The ordered chunks of one upload.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(
        belongs_to(
            aps_connetto_file_manifests::ConnettoFileManifest,
            foreign_key = manifest_id
        )
    )]
    #[diesel(primary_key(manifest_id, position))]
    #[table_model(
        foreign_key(
            (manifest_id),
            (::aps_connetto_file_manifests::connetto_file_manifests::id)
        )
    )]
    #[diesel(table_name = connetto_file_manifest_chunks)]
    pub struct ConnettoFileManifestChunk {
        /// Upload the chunk belongs to.
        #[infallible]
        manifest_id: i64,
        /// Zero-based position of the chunk in the file.
        position: i64,
        /// 32-byte content hash of the chunk.
        chunk_hash: Vec<u8>,
        /// Size of the chunk in bytes.
        chunk_len: i64,
        /// Whether this upload's copy of the chunk reached the store.
        #[table_model(database_default)]
        #[infallible]
        stored: bool,
    }
    impl ::diesel_builders::ValidateColumn<connetto_file_manifest_chunks::position>
        for <connetto_file_manifest_chunks::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(position: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if position < &0i64 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::connetto_file_manifest_chunks::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_file_manifest_chunks::position::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_file_manifest_chunks::chunk_hash>
        for <connetto_file_manifest_chunks::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(chunk_hash: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if chunk_hash.len() != 32usize {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_file_manifest_chunks::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::connetto_file_manifest_chunks::chunk_hash::NAME],
                        "octet_length(chunk_hash) = 32",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_file_manifest_chunks::chunk_len>
        for <connetto_file_manifest_chunks::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(chunk_len: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if chunk_len <= &0i64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::connetto_file_manifest_chunks::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_file_manifest_chunks::chunk_len::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ConnettoFileManifestChunk {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ConnettoFileManifestChunkKey {
            ConnettoFileManifestChunkKey { manifest_id: self.manifest_id, position: self.position }
        }
    }
    /// The primary key of a row of `connetto_file_manifest_chunks`.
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
    pub struct ConnettoFileManifestChunkKey {
        /// The `manifest_id` column of the key.
        pub manifest_id: i64,
        /// The `position` column of the key.
        pub position: i64,
    }
    /// Sets the primary key of a `connetto_file_manifest_chunks` row from one
    /// key on its builder.
    pub trait SetConnettoFileManifestChunkKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ConnettoFileManifestChunkKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ConnettoFileManifestChunkKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetConnettoFileManifestChunkKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_file_manifest_chunks::table>
            + ::diesel_builders::SetColumn<connetto_file_manifest_chunks::manifest_id>
            + ::diesel_builders::SetColumn<connetto_file_manifest_chunks::position>,
    {
        #[inline]
        fn key_ref(&mut self, key: ConnettoFileManifestChunkKey) -> &mut Self {
            ::diesel_builders::SetColumn::<connetto_file_manifest_chunks::manifest_id>::set_column(
                self,
                key.manifest_id,
            );
            ::diesel_builders::SetColumn::<connetto_file_manifest_chunks::position>::set_column(
                self,
                key.position,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `connetto_file_manifest_chunks` row
    /// from one key on its builder.
    pub trait TrySetConnettoFileManifestChunkKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ConnettoFileManifestChunkKey,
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
            key: ConnettoFileManifestChunkKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetConnettoFileManifestChunkKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_file_manifest_chunks::table>
            + ::diesel_builders::TrySetColumn<connetto_file_manifest_chunks::manifest_id>
            + ::diesel_builders::TrySetColumn<connetto_file_manifest_chunks::position>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                connetto_file_manifest_chunks::manifest_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                connetto_file_manifest_chunks::position,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ConnettoFileManifestChunkKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                connetto_file_manifest_chunks::manifest_id,
            >::try_set_column(self, key.manifest_id)?;
            ::diesel_builders::TrySetColumn::<
                connetto_file_manifest_chunks::position,
            >::try_set_column(self, key.position)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ConnettoFileManifestChunkKey>
        for (connetto_file_manifest_chunks::manifest_id, connetto_file_manifest_chunks::position)
    {
        type Output = <(
            connetto_file_manifest_chunks::manifest_id,
            connetto_file_manifest_chunks::position,
        ) as ::diesel::expression_methods::EqAll<(i64, i64)>>::Output;
        #[inline]
        fn eq_all(self, key: ConnettoFileManifestChunkKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.manifest_id, key.position))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        connetto_file_manifest_chunks,
        ::aps_connetto_file_manifests::connetto_file_manifests
    );
}
pub use connetto_file_manifest_chunks_model::*;
pub mod connetto_file_manifests_model {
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
    /// One upload of a file by one uploader, a user, a share link or an
    /// installation.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[table_model(surrogate_key)]
    #[diesel(table_name = connetto_file_manifests)]
    pub struct ConnettoFileManifest {
        /// Database-generated manifest number.
        id: i64,
        /// 32-byte content identity of the file.
        file_id: Vec<u8>,
        /// Declared size of the file in bytes.
        #[infallible]
        total_len: i64,
        /// Bytes the server accepted for this upload so far.
        #[table_model(database_default)]
        accepted_len: i64,
        /// Whether the upload completed and its file is servable.
        #[table_model(database_default)]
        #[infallible]
        committed: bool,
        /// Whether the store lost chunks this upload names, until a new upload
        /// restores them.
        #[table_model(database_default)]
        #[infallible]
        lost: bool,
        /// Declaration time, stamped by the database.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        created_at: ::rosetta_utc::TimestampUTC,
        /// User who uploaded the file, exclusive with the share link and the
        /// installation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        uploader_user_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of the share link the file was uploaded under.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        uploader_share_link_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Share link the file was uploaded under, within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        uploader_share_link_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of the installation that uploaded the file.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        uploader_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Installation that uploaded the file, within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        uploader_installation_id: Option<::rosetta_uuid::Uuid>,
        /// Key of the share link or installation that uploaded the file,
        /// matching the key of its attachments.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        uploader_key: Option<::rosetta_uuid::Uuid>,
        /// Another account whose device carried the upload for the uploader,
        /// `NULL` for the uploader's own upload.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        carried_by_user_id: Option<::rosetta_uuid::Uuid>,
    }
    impl ::diesel_builders::ValidateColumn<connetto_file_manifests::file_id>
        for <connetto_file_manifests::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(file_id: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if file_id.len() != 32usize {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_file_manifests::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::connetto_file_manifests::file_id::NAME],
                        "octet_length(file_id) = 32",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_file_manifests::accepted_len>
        for <connetto_file_manifests::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(accepted_len: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if accepted_len < &0i64 {
                return Err(
                    ::validation_errors::ValidationError::greater_than_value(
                        <crate::connetto_file_manifests::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_file_manifests::accepted_len::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<connetto_file_manifests::table>
        for <connetto_file_manifests::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(uploader_share_link_namespace_id), Some(uploader_share_link_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_manifests::uploader_share_link_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_manifests::uploader_share_link_id,
                >>::may_get_column_ref(self),
            ) && (*uploader_share_link_namespace_id).is_none()
                != (*uploader_share_link_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_file_manifests::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_file_manifests::uploader_share_link_namespace_id::NAME,
                            crate::connetto_file_manifests::uploader_share_link_id::NAME,
                        ],
                        "(uploader_share_link_namespace_id IS NULL) = (uploader_share_link_id IS NULL)",
                    ),
                );
            }
            if let (Some(uploader_installation_namespace_id), Some(uploader_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_manifests::uploader_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_manifests::uploader_installation_id,
                >>::may_get_column_ref(self),
            ) && (*uploader_installation_namespace_id).is_none()
                != (*uploader_installation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_file_manifests::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_file_manifests::uploader_installation_namespace_id::NAME,
                            crate::connetto_file_manifests::uploader_installation_id::NAME,
                        ],
                        "(uploader_installation_namespace_id IS NULL) = (uploader_installation_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(uploader_user_id),
                Some(uploader_share_link_id),
                Some(uploader_installation_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_manifests::uploader_user_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_manifests::uploader_share_link_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_manifests::uploader_installation_id,
                >>::may_get_column_ref(self),
            ) && !(((((*uploader_user_id).is_some() && (*uploader_share_link_id).is_none())
                && (*uploader_installation_id).is_none())
                || (((*uploader_user_id).is_none() && (*uploader_share_link_id).is_some())
                    && (*uploader_installation_id).is_none()))
                || (((*uploader_user_id).is_none() && (*uploader_share_link_id).is_none())
                    && (*uploader_installation_id).is_some()))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::connetto_file_manifests::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::connetto_file_manifests::uploader_user_id::NAME,
                            crate::connetto_file_manifests::uploader_share_link_id::NAME,
                            crate::connetto_file_manifests::uploader_installation_id::NAME,
                        ],
                        "((uploader_user_id IS NOT NULL) AND (uploader_share_link_id IS NULL) AND (uploader_installation_id IS NULL)) OR ((uploader_user_id IS NULL) AND (uploader_share_link_id IS NOT NULL) AND (uploader_installation_id IS NULL)) OR ((uploader_user_id IS NULL) AND (uploader_share_link_id IS NULL) AND (uploader_installation_id IS NOT NULL))",
                    ),
                );
            }
            if let (Some(total_len), Some(accepted_len)) = (
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_manifests::total_len,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_manifests::accepted_len,
                >>::may_get_column_ref(self),
            ) && accepted_len > total_len
            {
                return Err(
                    ::validation_errors::ValidationError::smaller_than(
                        <crate::connetto_file_manifests::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_file_manifests::accepted_len::NAME,
                        crate::connetto_file_manifests::total_len::NAME,
                    ),
                );
            }
            Ok(())
        }
    }
}
pub use connetto_file_manifests_model::*;
