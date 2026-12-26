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
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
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
        /// Key of the share link or installation that attached the file.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        attached_by_key: Option<::rosetta_uuid::Uuid>,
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
            (namespace_id, id, file_id),
            (
                ::aps_assets::connetto_file_attachments::resource_namespace_id,
                ::aps_assets::connetto_file_attachments::resource_id,
                ::aps_assets::connetto_file_attachments::file_id
            )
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
pub mod marker_models_model {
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
    /// Catalog of marker model definitions.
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
    #[diesel(table_name = marker_models)]
    pub struct MarkerModel {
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
        marker_models::namespace_id,
        marker_models::id,
        marker_models::organization_namespace_id,
        marker_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        marker_models::namespace_id,
        marker_models::id,
        marker_models::archived,
        marker_models::organization_namespace_id,
        marker_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for MarkerModel {
        fn get_column_ref(
            &self,
        ) -> &<marker_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for MarkerModel {
        fn get_column_ref(
            &self,
        ) -> &<marker_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for MarkerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<marker_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for MarkerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<marker_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for MarkerModel {
        fn get_column_ref(
            &self,
        ) -> &<marker_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for MarkerModel {
        fn get_column_ref(
            &self,
        ) -> &<marker_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl MarkerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> MarkerModelKey {
            MarkerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `marker_models`.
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
    pub struct MarkerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `marker_models` row from one key on its
    /// builder.
    pub trait SetMarkerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: MarkerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: MarkerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetMarkerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = marker_models::table>
            + ::diesel_builders::SetColumn<marker_models::namespace_id>
            + ::diesel_builders::SetColumn<marker_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: MarkerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<marker_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<marker_models::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `marker_models` row from one key on
    /// its builder.
    pub trait TrySetMarkerModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: MarkerModelKey,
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
            key: MarkerModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetMarkerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = marker_models::table>
            + ::diesel_builders::TrySetColumn<marker_models::namespace_id>
            + ::diesel_builders::TrySetColumn<marker_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<marker_models::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<marker_models::id>>::Error>,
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
            key: MarkerModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<marker_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<marker_models::id>::try_set_column(self, key.id)?;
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
    impl From<MarkerModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: MarkerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<MarkerModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: MarkerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<MarkerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: MarkerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<MarkerModelKey>
        for (marker_models::namespace_id, marker_models::id)
    {
        type Output = <(
            marker_models::namespace_id,
            marker_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: MarkerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `marker_models` the procedure runner renders.
    pub const MARKER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "marker_models",
            asset_table_name: "markers",
            model_column: "marker_model_id",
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
                    name: "marker_model_namespace_id",
                    label: Some("Namespace of `marker_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_id",
                    label: Some("Marker model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_organization_namespace_id",
                    label: Some("Namespace of `marker_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "marker_model_organization_id",
                    label: Some("connetto organization owning the row named by `marker_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(marker_models, ::aps_resources::asset_models);
    ::diesel::allow_tables_to_appear_in_same_query!(
        marker_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(marker_models, ::aps_resources::resources);
}
pub use marker_models_model::*;
pub mod markers_model {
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
    /// Physical markers tracked in APS inventory.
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
                marker_model_namespace_id,
                marker_model_id,
                marker_model_organization_namespace_id,
                marker_model_organization_id
            ),
            (
                ::aps_assets::marker_models::namespace_id,
                ::aps_assets::marker_models::id,
                ::aps_assets::marker_models::organization_namespace_id,
                ::aps_assets::marker_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                marker_model_namespace_id,
                marker_model_id,
                marker_model_archived,
                marker_model_organization_namespace_id,
                marker_model_organization_id
            ),
            (
                ::aps_assets::marker_models::namespace_id,
                ::aps_assets::marker_models::id,
                ::aps_assets::marker_models::archived,
                ::aps_assets::marker_models::organization_namespace_id,
                ::aps_assets::marker_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = markers)]
    pub struct Marker {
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
        /// Namespace of `marker_model_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        marker_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Marker model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        marker_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `marker_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        marker_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `marker_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        marker_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `marker_model_id`.
        #[table_model(database_default)]
        #[infallible]
        marker_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for Marker {
        fn get_column_ref(
            &self,
        ) -> &<markers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for Marker {
        fn get_column_ref(&self) -> &<markers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for Marker {
        fn get_column_ref(
            &self,
        ) -> &<markers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for Marker {
        fn get_column_ref(&self) -> &<markers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Marker {
        fn get_column_ref(
            &self,
        ) -> &<markers::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Marker {
        fn get_column_ref(&self) -> &<markers::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Marker {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> MarkerKey {
            MarkerKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `markers`.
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
    pub struct MarkerKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `markers` row from one key on its builder.
    pub trait SetMarkerKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: MarkerKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: MarkerKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetMarkerKey for T
    where
        T: ::diesel::associations::HasTable<Table = markers::table>
            + ::diesel_builders::SetColumn<markers::namespace_id>
            + ::diesel_builders::SetColumn<markers::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: MarkerKey) -> &mut Self {
            ::diesel_builders::SetColumn::<markers::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<markers::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `markers` row from one key on its
    /// builder.
    pub trait TrySetMarkerKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: MarkerKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(mut self, key: MarkerKey) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetMarkerKey for T
    where
        T: ::diesel::associations::HasTable<Table = markers::table>
            + ::diesel_builders::TrySetColumn<markers::namespace_id>
            + ::diesel_builders::TrySetColumn<markers::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<markers::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<markers::id>>::Error>,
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
            key: MarkerKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<markers::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<markers::id>::try_set_column(self, key.id)?;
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
    impl From<MarkerKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: MarkerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<MarkerKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: MarkerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<MarkerKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: MarkerKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<MarkerKey> for (markers::namespace_id, markers::id) {
        type Output =
            <(markers::namespace_id, markers::id) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: MarkerKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(markers, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(markers, ::aps_assets::marker_models);
    ::diesel::allow_tables_to_appear_in_same_query!(markers, ::aps_assets::physical_assets);
    ::diesel::allow_tables_to_appear_in_same_query!(markers, ::aps_resources::resources);
}
pub use markers_model::*;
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
                    name: "panel_model_namespace_id",
                    label: Some("Namespace of `panel_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "panel_model_id",
                    label: Some("Panel model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "panel_model_organization_namespace_id",
                    label: Some("Namespace of `panel_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "panel_model_organization_id",
                    label: Some("connetto organization owning the row named by `panel_model_id`."),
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
pub mod personal_protective_equipment_models_model {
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
    /// Catalog of personal protective equipment model definitions.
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
    #[diesel(table_name = personal_protective_equipment_models)]
    pub struct PersonalProtectiveEquipmentModel {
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
        personal_protective_equipment_models::namespace_id,
        personal_protective_equipment_models::id,
        personal_protective_equipment_models::organization_namespace_id,
        personal_protective_equipment_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        personal_protective_equipment_models::namespace_id,
        personal_protective_equipment_models::id,
        personal_protective_equipment_models::archived,
        personal_protective_equipment_models::organization_namespace_id,
        personal_protective_equipment_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for PersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<personal_protective_equipment_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id>
        for PersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<personal_protective_equipment_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for PersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<personal_protective_equipment_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for PersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<personal_protective_equipment_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for PersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<personal_protective_equipment_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for PersonalProtectiveEquipmentModel
    {
        fn get_column_ref(
            &self,
        ) -> &<personal_protective_equipment_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl PersonalProtectiveEquipmentModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PersonalProtectiveEquipmentModelKey {
            PersonalProtectiveEquipmentModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `personal_protective_equipment_models`.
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
    pub struct PersonalProtectiveEquipmentModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `personal_protective_equipment_models` row
    /// from one key on its builder.
    pub trait SetPersonalProtectiveEquipmentModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PersonalProtectiveEquipmentModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PersonalProtectiveEquipmentModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPersonalProtectiveEquipmentModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = personal_protective_equipment_models::table>
            + ::diesel_builders::SetColumn<personal_protective_equipment_models::namespace_id>
            + ::diesel_builders::SetColumn<personal_protective_equipment_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PersonalProtectiveEquipmentModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                personal_protective_equipment_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<personal_protective_equipment_models::id>::set_column(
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
    /// Checks and sets the primary key of a
    /// `personal_protective_equipment_models` row from one key on its builder.
    pub trait TrySetPersonalProtectiveEquipmentModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PersonalProtectiveEquipmentModelKey,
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
            key: PersonalProtectiveEquipmentModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPersonalProtectiveEquipmentModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = personal_protective_equipment_models::table>
            + ::diesel_builders::TrySetColumn<personal_protective_equipment_models::namespace_id>
            + ::diesel_builders::TrySetColumn<personal_protective_equipment_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                personal_protective_equipment_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    personal_protective_equipment_models::id,
                >>::Error,
            >,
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
            key: PersonalProtectiveEquipmentModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                personal_protective_equipment_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                personal_protective_equipment_models::id,
            >::try_set_column(self, key.id)?;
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
    impl From<PersonalProtectiveEquipmentModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: PersonalProtectiveEquipmentModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PersonalProtectiveEquipmentModelKey>
        for ::aps_physical_asset_models::PhysicalAssetModelKey
    {
        #[inline]
        fn from(key: PersonalProtectiveEquipmentModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PersonalProtectiveEquipmentModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PersonalProtectiveEquipmentModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PersonalProtectiveEquipmentModelKey>
        for (
            personal_protective_equipment_models::namespace_id,
            personal_protective_equipment_models::id,
        )
    {
        type Output =
            <(
                personal_protective_equipment_models::namespace_id,
                personal_protective_equipment_models::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: PersonalProtectiveEquipmentModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `personal_protective_equipment_models` the procedure runner
    /// renders.
    pub const PERSONAL_PROTECTIVE_EQUIPMENT_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "personal_protective_equipment_models",
            asset_table_name: "personal_protective_equipments",
            model_column: "personal_protective_equipment_model_id",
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
                    name: "personal_protective_equipment_model_namespace_id",
                    label: Some("Namespace of `personal_protective_equipment_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "personal_protective_equipment_model_id",
                    label: Some("PPE model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "personal_protective_equipment_model_organization_namespace_id",
                    label: Some(
                        "Namespace of `personal_protective_equipment_model_organization_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "personal_protective_equipment_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `personal_protective_equipment_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        personal_protective_equipment_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        personal_protective_equipment_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        personal_protective_equipment_models,
        ::aps_resources::resources
    );
}
pub use personal_protective_equipment_models_model::*;
pub mod personal_protective_equipments_model {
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
    /// Physical personal protective equipment assets tracked in APS inventory.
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
                personal_protective_equipment_model_namespace_id,
                personal_protective_equipment_model_id,
                personal_protective_equipment_model_organization_namespace_id,
                personal_protective_equipment_model_organization_id
            ),
            (
                ::aps_assets::personal_protective_equipment_models::namespace_id,
                ::aps_assets::personal_protective_equipment_models::id,
                ::aps_assets::personal_protective_equipment_models::organization_namespace_id,
                ::aps_assets::personal_protective_equipment_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                personal_protective_equipment_model_namespace_id,
                personal_protective_equipment_model_id,
                personal_protective_equipment_model_archived,
                personal_protective_equipment_model_organization_namespace_id,
                personal_protective_equipment_model_organization_id
            ),
            (
                ::aps_assets::personal_protective_equipment_models::namespace_id,
                ::aps_assets::personal_protective_equipment_models::id,
                ::aps_assets::personal_protective_equipment_models::archived,
                ::aps_assets::personal_protective_equipment_models::organization_namespace_id,
                ::aps_assets::personal_protective_equipment_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = personal_protective_equipments)]
    pub struct PersonalProtectiveEquipment {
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
        /// Namespace of `personal_protective_equipment_model_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        personal_protective_equipment_model_namespace_id: ::rosetta_uuid::Uuid,
        /// PPE model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        personal_protective_equipment_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `personal_protective_equipment_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        personal_protective_equipment_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `personal_protective_equipment_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        personal_protective_equipment_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `personal_protective_equipment_model_id`.
        #[table_model(database_default)]
        #[infallible]
        personal_protective_equipment_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id>
        for PersonalProtectiveEquipment
    {
        fn get_column_ref(
            &self,
        ) -> &<personal_protective_equipments::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for PersonalProtectiveEquipment {
        fn get_column_ref(
            &self,
        ) -> &<personal_protective_equipments::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id>
        for PersonalProtectiveEquipment
    {
        fn get_column_ref(
            &self,
        ) -> &<personal_protective_equipments::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for PersonalProtectiveEquipment {
        fn get_column_ref(
            &self,
        ) -> &<personal_protective_equipments::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for PersonalProtectiveEquipment
    {
        fn get_column_ref(
            &self,
        ) -> &<personal_protective_equipments::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PersonalProtectiveEquipment {
        fn get_column_ref(
            &self,
        ) -> &<personal_protective_equipments::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl PersonalProtectiveEquipment {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PersonalProtectiveEquipmentKey {
            PersonalProtectiveEquipmentKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `personal_protective_equipments`.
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
    pub struct PersonalProtectiveEquipmentKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `personal_protective_equipments` row from one
    /// key on its builder.
    pub trait SetPersonalProtectiveEquipmentKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PersonalProtectiveEquipmentKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PersonalProtectiveEquipmentKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPersonalProtectiveEquipmentKey for T
    where
        T: ::diesel::associations::HasTable<Table = personal_protective_equipments::table>
            + ::diesel_builders::SetColumn<personal_protective_equipments::namespace_id>
            + ::diesel_builders::SetColumn<personal_protective_equipments::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PersonalProtectiveEquipmentKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                personal_protective_equipments::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<personal_protective_equipments::id>::set_column(
                self, key.id,
            );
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
    /// Checks and sets the primary key of a `personal_protective_equipments`
    /// row from one key on its builder.
    pub trait TrySetPersonalProtectiveEquipmentKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PersonalProtectiveEquipmentKey,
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
            key: PersonalProtectiveEquipmentKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPersonalProtectiveEquipmentKey for T
    where
        T: ::diesel::associations::HasTable<Table = personal_protective_equipments::table>
            + ::diesel_builders::TrySetColumn<personal_protective_equipments::namespace_id>
            + ::diesel_builders::TrySetColumn<personal_protective_equipments::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                personal_protective_equipments::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<personal_protective_equipments::id>>::Error,
        >,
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
            key: PersonalProtectiveEquipmentKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                personal_protective_equipments::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<personal_protective_equipments::id>::try_set_column(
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
    impl From<PersonalProtectiveEquipmentKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: PersonalProtectiveEquipmentKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PersonalProtectiveEquipmentKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: PersonalProtectiveEquipmentKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PersonalProtectiveEquipmentKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PersonalProtectiveEquipmentKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PersonalProtectiveEquipmentKey>
        for (personal_protective_equipments::namespace_id, personal_protective_equipments::id)
    {
        type Output = <(
            personal_protective_equipments::namespace_id,
            personal_protective_equipments::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PersonalProtectiveEquipmentKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        personal_protective_equipments,
        ::aps_assets::assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        personal_protective_equipments,
        ::aps_assets::personal_protective_equipment_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        personal_protective_equipments,
        ::aps_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        personal_protective_equipments,
        ::aps_resources::resources
    );
}
pub use personal_protective_equipments_model::*;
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
pub mod pipette_tip_models_model {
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
    /// Catalog of pipette tip model definitions.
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
    #[diesel(table_name = pipette_tip_models)]
    pub struct PipetteTipModel {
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
        pipette_tip_models::namespace_id,
        pipette_tip_models::id,
        pipette_tip_models::organization_namespace_id,
        pipette_tip_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        pipette_tip_models::namespace_id,
        pipette_tip_models::id,
        pipette_tip_models::archived,
        pipette_tip_models::organization_namespace_id,
        pipette_tip_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id> for PipetteTipModel {
        fn get_column_ref(
            &self,
        ) -> &<pipette_tip_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for PipetteTipModel {
        fn get_column_ref(
            &self,
        ) -> &<pipette_tip_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for PipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<pipette_tip_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for PipetteTipModel
    {
        fn get_column_ref(
            &self,
        ) -> &<pipette_tip_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PipetteTipModel {
        fn get_column_ref(
            &self,
        ) -> &<pipette_tip_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PipetteTipModel {
        fn get_column_ref(
            &self,
        ) -> &<pipette_tip_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PipetteTipModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PipetteTipModelKey {
            PipetteTipModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `pipette_tip_models`.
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
    pub struct PipetteTipModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `pipette_tip_models` row from one key on its
    /// builder.
    pub trait SetPipetteTipModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PipetteTipModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PipetteTipModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPipetteTipModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = pipette_tip_models::table>
            + ::diesel_builders::SetColumn<pipette_tip_models::namespace_id>
            + ::diesel_builders::SetColumn<pipette_tip_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PipetteTipModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<pipette_tip_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<pipette_tip_models::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `pipette_tip_models` row from one
    /// key on its builder.
    pub trait TrySetPipetteTipModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PipetteTipModelKey,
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
            key: PipetteTipModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPipetteTipModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = pipette_tip_models::table>
            + ::diesel_builders::TrySetColumn<pipette_tip_models::namespace_id>
            + ::diesel_builders::TrySetColumn<pipette_tip_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<pipette_tip_models::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<pipette_tip_models::id>>::Error>,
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
            key: PipetteTipModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<pipette_tip_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<pipette_tip_models::id>::try_set_column(
                self, key.id,
            )?;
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
    impl From<PipetteTipModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: PipetteTipModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PipetteTipModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: PipetteTipModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PipetteTipModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PipetteTipModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PipetteTipModelKey>
        for (pipette_tip_models::namespace_id, pipette_tip_models::id)
    {
        type Output = <(
            pipette_tip_models::namespace_id,
            pipette_tip_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PipetteTipModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `pipette_tip_models` the procedure runner renders.
    pub const PIPETTE_TIP_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "pipette_tip_models",
            asset_table_name: "pipette_tips",
            model_column: "pipette_tip_model_id",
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
                    name: "pipette_tip_model_namespace_id",
                    label: Some("Namespace of `pipette_tip_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_id",
                    label: Some("Pipette tip model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_organization_namespace_id",
                    label: Some("Namespace of `pipette_tip_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "pipette_tip_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `pipette_tip_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        pipette_tip_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        pipette_tip_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(pipette_tip_models, ::aps_resources::resources);
}
pub use pipette_tip_models_model::*;
pub mod pipette_tips_model {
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
    /// Physical pipette tip assets tracked in APS inventory.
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
                pipette_tip_model_namespace_id,
                pipette_tip_model_id,
                pipette_tip_model_organization_namespace_id,
                pipette_tip_model_organization_id
            ),
            (
                ::aps_assets::pipette_tip_models::namespace_id,
                ::aps_assets::pipette_tip_models::id,
                ::aps_assets::pipette_tip_models::organization_namespace_id,
                ::aps_assets::pipette_tip_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                pipette_tip_model_namespace_id,
                pipette_tip_model_id,
                pipette_tip_model_archived,
                pipette_tip_model_organization_namespace_id,
                pipette_tip_model_organization_id
            ),
            (
                ::aps_assets::pipette_tip_models::namespace_id,
                ::aps_assets::pipette_tip_models::id,
                ::aps_assets::pipette_tip_models::archived,
                ::aps_assets::pipette_tip_models::organization_namespace_id,
                ::aps_assets::pipette_tip_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = pipette_tips)]
    pub struct PipetteTip {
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
        /// Namespace of `pipette_tip_model_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pipette_tip_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Pipette tip model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pipette_tip_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `pipette_tip_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pipette_tip_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `pipette_tip_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        pipette_tip_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `pipette_tip_model_id`.
        #[table_model(database_default)]
        #[infallible]
        pipette_tip_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for PipetteTip {
        fn get_column_ref(
            &self,
        ) -> &<pipette_tips::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for PipetteTip {
        fn get_column_ref(
            &self,
        ) -> &<pipette_tips::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for PipetteTip {
        fn get_column_ref(
            &self,
        ) -> &<pipette_tips::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for PipetteTip {
        fn get_column_ref(
            &self,
        ) -> &<pipette_tips::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PipetteTip {
        fn get_column_ref(
            &self,
        ) -> &<pipette_tips::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PipetteTip {
        fn get_column_ref(
            &self,
        ) -> &<pipette_tips::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PipetteTip {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PipetteTipKey {
            PipetteTipKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `pipette_tips`.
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
    pub struct PipetteTipKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `pipette_tips` row from one key on its
    /// builder.
    pub trait SetPipetteTipKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PipetteTipKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PipetteTipKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPipetteTipKey for T
    where
        T: ::diesel::associations::HasTable<Table = pipette_tips::table>
            + ::diesel_builders::SetColumn<pipette_tips::namespace_id>
            + ::diesel_builders::SetColumn<pipette_tips::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PipetteTipKey) -> &mut Self {
            ::diesel_builders::SetColumn::<pipette_tips::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<pipette_tips::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `pipette_tips` row from one key on
    /// its builder.
    pub trait TrySetPipetteTipKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PipetteTipKey,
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
            key: PipetteTipKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPipetteTipKey for T
    where
        T: ::diesel::associations::HasTable<Table = pipette_tips::table>
            + ::diesel_builders::TrySetColumn<pipette_tips::namespace_id>
            + ::diesel_builders::TrySetColumn<pipette_tips::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<pipette_tips::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<pipette_tips::id>>::Error>,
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
            key: PipetteTipKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<pipette_tips::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<pipette_tips::id>::try_set_column(self, key.id)?;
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
    impl From<PipetteTipKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: PipetteTipKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PipetteTipKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: PipetteTipKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PipetteTipKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PipetteTipKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PipetteTipKey>
        for (pipette_tips::namespace_id, pipette_tips::id)
    {
        type Output = <(
            pipette_tips::namespace_id,
            pipette_tips::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PipetteTipKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(pipette_tips, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(pipette_tips, ::aps_assets::physical_assets);
    ::diesel::allow_tables_to_appear_in_same_query!(pipette_tips, ::aps_assets::pipette_tip_models);
    ::diesel::allow_tables_to_appear_in_same_query!(pipette_tips, ::aps_resources::resources);
}
pub use pipette_tips_model::*;
pub mod volume_measuring_device_models_model {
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
    /// Catalog of volume-measuring device model definitions.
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
    #[diesel(table_name = volume_measuring_device_models)]
    pub struct VolumeMeasuringDeviceModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from `physical_asset_models`.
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
        volume_measuring_device_models::namespace_id,
        volume_measuring_device_models::id,
        volume_measuring_device_models::organization_namespace_id,
        volume_measuring_device_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        volume_measuring_device_models::namespace_id,
        volume_measuring_device_models::id,
        volume_measuring_device_models::archived,
        volume_measuring_device_models::organization_namespace_id,
        volume_measuring_device_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::namespace_id>
        for VolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::asset_models::id> for VolumeMeasuringDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for VolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for VolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for VolumeMeasuringDeviceModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for VolumeMeasuringDeviceModel {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_device_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl VolumeMeasuringDeviceModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> VolumeMeasuringDeviceModelKey {
            VolumeMeasuringDeviceModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `volume_measuring_device_models`.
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
    pub struct VolumeMeasuringDeviceModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `volume_measuring_device_models` row from one
    /// key on its builder.
    pub trait SetVolumeMeasuringDeviceModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: VolumeMeasuringDeviceModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: VolumeMeasuringDeviceModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetVolumeMeasuringDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = volume_measuring_device_models::table>
            + ::diesel_builders::SetColumn<volume_measuring_device_models::namespace_id>
            + ::diesel_builders::SetColumn<volume_measuring_device_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: VolumeMeasuringDeviceModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                volume_measuring_device_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<volume_measuring_device_models::id>::set_column(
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
    /// Checks and sets the primary key of a `volume_measuring_device_models`
    /// row from one key on its builder.
    pub trait TrySetVolumeMeasuringDeviceModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: VolumeMeasuringDeviceModelKey,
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
            key: VolumeMeasuringDeviceModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetVolumeMeasuringDeviceModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = volume_measuring_device_models::table>
            + ::diesel_builders::TrySetColumn<volume_measuring_device_models::namespace_id>
            + ::diesel_builders::TrySetColumn<volume_measuring_device_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::asset_models::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                volume_measuring_device_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<volume_measuring_device_models::id>>::Error,
        >,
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
            key: VolumeMeasuringDeviceModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                volume_measuring_device_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<volume_measuring_device_models::id>::try_set_column(
                self, key.id,
            )?;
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
    impl From<VolumeMeasuringDeviceModelKey> for ::aps_resources::AssetModelKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumeMeasuringDeviceModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumeMeasuringDeviceModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<VolumeMeasuringDeviceModelKey>
        for (volume_measuring_device_models::namespace_id, volume_measuring_device_models::id)
    {
        type Output = <(
            volume_measuring_device_models::namespace_id,
            volume_measuring_device_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: VolumeMeasuringDeviceModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `volume_measuring_device_models` the procedure runner renders.
    pub const VOLUME_MEASURING_DEVICE_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "volume_measuring_device_models",
            asset_table_name: "volume_measuring_devices",
            model_column: "volume_measuring_device_model_id",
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
                    name: "volume_measuring_device_model_namespace_id",
                    label: Some("Namespace of `volume_measuring_device_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volume_measuring_device_model_id",
                    label: Some("Volume-measuring model instantiated by this physical asset."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volume_measuring_device_model_organization_namespace_id",
                    label: Some("Namespace of `volume_measuring_device_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volume_measuring_device_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `volume_measuring_device_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_device_models,
        ::aps_resources::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_device_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_device_models,
        ::aps_resources::resources
    );
}
pub use volume_measuring_device_models_model::*;
pub mod volume_measuring_devices_model {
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
    /// Physical volume-measuring devices tracked in APS inventory.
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
                volume_measuring_device_model_namespace_id,
                volume_measuring_device_model_id,
                volume_measuring_device_model_organization_namespace_id,
                volume_measuring_device_model_organization_id
            ),
            (
                ::aps_assets::volume_measuring_device_models::namespace_id,
                ::aps_assets::volume_measuring_device_models::id,
                ::aps_assets::volume_measuring_device_models::organization_namespace_id,
                ::aps_assets::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                volume_measuring_device_model_namespace_id,
                volume_measuring_device_model_id,
                volume_measuring_device_model_archived,
                volume_measuring_device_model_organization_namespace_id,
                volume_measuring_device_model_organization_id
            ),
            (
                ::aps_assets::volume_measuring_device_models::namespace_id,
                ::aps_assets::volume_measuring_device_models::id,
                ::aps_assets::volume_measuring_device_models::archived,
                ::aps_assets::volume_measuring_device_models::organization_namespace_id,
                ::aps_assets::volume_measuring_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = volume_measuring_devices)]
    pub struct VolumeMeasuringDevice {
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
        /// Namespace of `volume_measuring_device_model_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volume_measuring_device_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Volume-measuring model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volume_measuring_device_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `volume_measuring_device_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volume_measuring_device_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `volume_measuring_device_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        volume_measuring_device_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `volume_measuring_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        volume_measuring_device_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for VolumeMeasuringDevice {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for VolumeMeasuringDevice {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id>
        for VolumeMeasuringDevice
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for VolumeMeasuringDevice {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for VolumeMeasuringDevice
    {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for VolumeMeasuringDevice {
        fn get_column_ref(
            &self,
        ) -> &<volume_measuring_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl VolumeMeasuringDevice {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> VolumeMeasuringDeviceKey {
            VolumeMeasuringDeviceKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `volume_measuring_devices`.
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
    pub struct VolumeMeasuringDeviceKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `volume_measuring_devices` row from one key on
    /// its builder.
    pub trait SetVolumeMeasuringDeviceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: VolumeMeasuringDeviceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: VolumeMeasuringDeviceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetVolumeMeasuringDeviceKey for T
    where
        T: ::diesel::associations::HasTable<Table = volume_measuring_devices::table>
            + ::diesel_builders::SetColumn<volume_measuring_devices::namespace_id>
            + ::diesel_builders::SetColumn<volume_measuring_devices::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: VolumeMeasuringDeviceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<volume_measuring_devices::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<volume_measuring_devices::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `volume_measuring_devices` row from
    /// one key on its builder.
    pub trait TrySetVolumeMeasuringDeviceKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: VolumeMeasuringDeviceKey,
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
            key: VolumeMeasuringDeviceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetVolumeMeasuringDeviceKey for T
    where
        T: ::diesel::associations::HasTable<Table = volume_measuring_devices::table>
            + ::diesel_builders::TrySetColumn<volume_measuring_devices::namespace_id>
            + ::diesel_builders::TrySetColumn<volume_measuring_devices::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<volume_measuring_devices::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<volume_measuring_devices::id>>::Error>,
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
            key: VolumeMeasuringDeviceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                volume_measuring_devices::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<volume_measuring_devices::id>::try_set_column(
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
    impl From<VolumeMeasuringDeviceKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumeMeasuringDeviceKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumeMeasuringDeviceKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: VolumeMeasuringDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<VolumeMeasuringDeviceKey>
        for (volume_measuring_devices::namespace_id, volume_measuring_devices::id)
    {
        type Output = <(
            volume_measuring_devices::namespace_id,
            volume_measuring_devices::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: VolumeMeasuringDeviceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(volume_measuring_devices, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_devices,
        ::aps_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_devices,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volume_measuring_devices,
        ::aps_assets::volume_measuring_device_models
    );
}
pub use volume_measuring_devices_model::*;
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
pub mod weighing_devices_model {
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
    /// Physical weighing devices tracked in APS inventory.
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
                weighing_device_model_namespace_id,
                weighing_device_model_id,
                weighing_device_model_organization_namespace_id,
                weighing_device_model_organization_id
            ),
            (
                ::aps_physical_asset_models::weighing_device_models::namespace_id,
                ::aps_physical_asset_models::weighing_device_models::id,
                ::aps_physical_asset_models::weighing_device_models::organization_namespace_id,
                ::aps_physical_asset_models::weighing_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighing_device_model_namespace_id,
                weighing_device_model_id,
                weighing_device_model_archived,
                weighing_device_model_organization_namespace_id,
                weighing_device_model_organization_id
            ),
            (
                ::aps_physical_asset_models::weighing_device_models::namespace_id,
                ::aps_physical_asset_models::weighing_device_models::id,
                ::aps_physical_asset_models::weighing_device_models::archived,
                ::aps_physical_asset_models::weighing_device_models::organization_namespace_id,
                ::aps_physical_asset_models::weighing_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = weighing_devices)]
    pub struct WeighingDevice {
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
        /// Namespace of `weighing_device_model_id`.
        #[same_as(aps_assets::physical_assets::physical_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_device_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Weighing-device model instantiated by this physical asset.
        #[same_as(aps_assets::physical_assets::physical_asset_model_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_device_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighing_device_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_device_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `weighing_device_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_device_model_organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_assets::physical_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `weighing_device_model_id`.
        #[table_model(database_default)]
        #[infallible]
        weighing_device_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::namespace_id> for WeighingDevice {
        fn get_column_ref(
            &self,
        ) -> &<weighing_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::assets::id> for WeighingDevice {
        fn get_column_ref(
            &self,
        ) -> &<weighing_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::namespace_id> for WeighingDevice {
        fn get_column_ref(
            &self,
        ) -> &<weighing_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_assets::physical_assets::id> for WeighingDevice {
        fn get_column_ref(
            &self,
        ) -> &<weighing_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for WeighingDevice {
        fn get_column_ref(
            &self,
        ) -> &<weighing_devices::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for WeighingDevice {
        fn get_column_ref(
            &self,
        ) -> &<weighing_devices::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl WeighingDevice {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> WeighingDeviceKey {
            WeighingDeviceKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `weighing_devices`.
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
    pub struct WeighingDeviceKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `weighing_devices` row from one key on its
    /// builder.
    pub trait SetWeighingDeviceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: WeighingDeviceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: WeighingDeviceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetWeighingDeviceKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_devices::table>
            + ::diesel_builders::SetColumn<weighing_devices::namespace_id>
            + ::diesel_builders::SetColumn<weighing_devices::id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::assets::id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: WeighingDeviceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<weighing_devices::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<weighing_devices::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `weighing_devices` row from one key
    /// on its builder.
    pub trait TrySetWeighingDeviceKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: WeighingDeviceKey,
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
            key: WeighingDeviceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighingDeviceKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_devices::table>
            + ::diesel_builders::TrySetColumn<weighing_devices::namespace_id>
            + ::diesel_builders::TrySetColumn<weighing_devices::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_assets::physical_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<weighing_devices::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<weighing_devices::id>>::Error>,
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
            key: WeighingDeviceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<weighing_devices::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<weighing_devices::id>::try_set_column(self, key.id)?;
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
    impl From<WeighingDeviceKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: WeighingDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighingDeviceKey> for ::aps_assets::PhysicalAssetKey {
        #[inline]
        fn from(key: WeighingDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighingDeviceKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: WeighingDeviceKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<WeighingDeviceKey>
        for (weighing_devices::namespace_id, weighing_devices::id)
    {
        type Output = <(
            weighing_devices::namespace_id,
            weighing_devices::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: WeighingDeviceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(weighing_devices, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_devices,
        ::aps_assets::physical_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(weighing_devices, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_devices,
        ::aps_physical_asset_models::weighing_device_models
    );
}
pub use weighing_devices_model::*;
