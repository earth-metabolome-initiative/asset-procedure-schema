#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_digital_asset_models;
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
    /// Asset models of digital files, each with the media type of its files.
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
        digital_asset_models::organization_namespace_id,
        digital_asset_models::organization_id
    );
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
                    label: "Namespace of `organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: "connetto organization owning the row.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "digital_asset_model_namespace_id",
                    label: "Namespace of `digital_asset_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "digital_asset_model_id",
                    label: "Model of the asset, which must be a digital asset model.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "digital_asset_model_organization_namespace_id",
                    label: "Namespace of `digital_asset_model_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "digital_asset_model_organization_id",
                    label: "connetto organization owning the row named by `digital_asset_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "file_id",
                    label: "Content identity of the file the asset is, attached to the asset before the asset names it.",
                    sql_type: procedure_like::shape::SqlType::Bytea,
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
                ::aps_digital_asset_models::digital_asset_models::namespace_id,
                ::aps_digital_asset_models::digital_asset_models::id,
                ::aps_digital_asset_models::digital_asset_models::organization_namespace_id,
                ::aps_digital_asset_models::digital_asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id, file_id),
            (
                ::aps_digital_asset_models::connetto_file_attachments::resource_namespace_id,
                ::aps_digital_asset_models::connetto_file_attachments::resource_id,
                ::aps_digital_asset_models::connetto_file_attachments::file_id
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
        pub fn connetto_file_attachment_key(
            &self,
        ) -> ::aps_digital_asset_models::ConnettoFileAttachmentKey {
            ::aps_digital_asset_models::ConnettoFileAttachmentKey {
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
            key: ::aps_digital_asset_models::ConnettoFileAttachmentKey,
        ) -> &mut Self;
        /// Sets `namespace_id`, `id`, `file_id` from `key`.
        #[inline]
        #[must_use]
        fn connetto_file_attachment_key(
            mut self,
            key: ::aps_digital_asset_models::ConnettoFileAttachmentKey,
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
            key: ::aps_digital_asset_models::ConnettoFileAttachmentKey,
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
            key: ::aps_digital_asset_models::ConnettoFileAttachmentKey,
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
            key: ::aps_digital_asset_models::ConnettoFileAttachmentKey,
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
            key: ::aps_digital_asset_models::ConnettoFileAttachmentKey,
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
        ::aps_digital_asset_models::connetto_file_attachments
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        digital_assets,
        ::aps_digital_asset_models::digital_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(digital_assets, ::aps_resources::resources);
}
pub use digital_assets_model::*;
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
        aps_digital_asset_models::digital_asset_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_digital_asset_models::digital_asset_models::namespace_id,
                ::aps_digital_asset_models::digital_asset_models::id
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
        #[same_as(aps_digital_asset_models::digital_asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_digital_asset_models::digital_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Image media type pinned to the digital model.
        #[same_as(aps_digital_asset_models::digital_asset_models::mime_type)]
        mime_type: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_digital_asset_models::digital_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        photograph_models::namespace_id,
        photograph_models::id,
        photograph_models::organization_namespace_id,
        photograph_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        photograph_models::namespace_id,
        photograph_models::id,
        photograph_models::archived,
        photograph_models::organization_namespace_id,
        photograph_models::organization_id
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
    impl ::diesel_builders::GetColumn<aps_digital_asset_models::digital_asset_models::namespace_id>
        for PhotographModel
    {
        fn get_column_ref(
            &self,
        ) -> &<photograph_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_digital_asset_models::digital_asset_models::id>
        for PhotographModel
    {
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
            + ::diesel_builders::SetColumn<
                ::aps_digital_asset_models::digital_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_digital_asset_models::digital_asset_models::id>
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
                ::aps_digital_asset_models::digital_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_digital_asset_models::digital_asset_models::id,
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
            + ::diesel_builders::TrySetColumn<
                ::aps_digital_asset_models::digital_asset_models::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_digital_asset_models::digital_asset_models::id>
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
                ::aps_digital_asset_models::digital_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_digital_asset_models::digital_asset_models::id,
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
                ::aps_digital_asset_models::digital_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_digital_asset_models::digital_asset_models::id,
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
    impl From<PhotographModelKey> for ::aps_digital_asset_models::DigitalAssetModelKey {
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
                    name: "photograph_model_namespace_id",
                    label: "Namespace of `photograph_model_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "photograph_model_id",
                    label: "Image model instantiated by this photograph.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "photograph_model_organization_namespace_id",
                    label: "Namespace of `photograph_model_organization_id`.",
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "photograph_model_organization_id",
                    label: "connetto organization owning the row named by `photograph_model_id`.",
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
        ::aps_digital_asset_models::digital_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(photograph_models, ::aps_resources::resources);
}
pub use photograph_models_model::*;
pub mod photograph_procedure_templates_model {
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
    /// Typed slots and parameters for photograph.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_procedure_templates::procedure_templates
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photographed_with_model_namespace_id,
                photographed_with_model_id,
                photographed_with_model_organization_namespace_id,
                photographed_with_model_organization_id
            ),
            (
                ::aps_camera_models::camera_models::namespace_id,
                ::aps_camera_models::camera_models::id,
                ::aps_camera_models::camera_models::organization_namespace_id,
                ::aps_camera_models::camera_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photographed_asset_model_namespace_id,
                photographed_asset_model_id,
                photographed_asset_model_organization_namespace_id,
                photographed_asset_model_organization_id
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
                photograph_model_namespace_id,
                photograph_model_id,
                photograph_model_organization_namespace_id,
                photograph_model_organization_id
            ),
            (
                ::aps_digital_asset_models::photograph_models::namespace_id,
                ::aps_digital_asset_models::photograph_models::id,
                ::aps_digital_asset_models::photograph_models::organization_namespace_id,
                ::aps_digital_asset_models::photograph_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photographed_with_slot_namespace_id,
                photographed_with_slot_id,
                namespace_id,
                id,
                photographed_with_model_namespace_id,
                photographed_with_model_id,
                photographed_with_slot_role_id,
                organization_namespace_id,
                organization_id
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
                photographed_asset_slot_namespace_id,
                photographed_asset_slot_id,
                namespace_id,
                id,
                photographed_asset_model_namespace_id,
                photographed_asset_model_id,
                photographed_asset_slot_role_id,
                organization_namespace_id,
                organization_id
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
                photograph_slot_namespace_id,
                photograph_slot_id,
                namespace_id,
                id,
                photograph_model_namespace_id,
                photograph_model_id,
                photograph_slot_role_id,
                organization_namespace_id,
                organization_id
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
                photographed_with_model_namespace_id,
                photographed_with_model_id,
                photographed_with_model_archived,
                photographed_with_model_organization_namespace_id,
                photographed_with_model_organization_id
            ),
            (
                ::aps_camera_models::camera_models::namespace_id,
                ::aps_camera_models::camera_models::id,
                ::aps_camera_models::camera_models::archived,
                ::aps_camera_models::camera_models::organization_namespace_id,
                ::aps_camera_models::camera_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photographed_asset_model_namespace_id,
                photographed_asset_model_id,
                photographed_asset_model_archived,
                photographed_asset_model_organization_namespace_id,
                photographed_asset_model_organization_id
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
                ::aps_digital_asset_models::photograph_models::namespace_id,
                ::aps_digital_asset_models::photograph_models::id,
                ::aps_digital_asset_models::photograph_models::archived,
                ::aps_digital_asset_models::photograph_models::organization_namespace_id,
                ::aps_digital_asset_models::photograph_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = photograph_procedure_templates)]
    pub struct PhotographProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `photographed_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `photographed_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `photographed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `photographed_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_with_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `photographed_with_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_with_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `photographed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_with_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `photographed_with` slot.
        #[table_model(generated)]
        photographed_with_slot_role_id: String,
        /// Namespace of `photographed_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_asset_slot_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Slot declaring the `photographed_asset` assets, absent when the
        /// photograph shows no asset, such as an overview of a site.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_asset_slot_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `photographed_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Admissible model for the `photographed_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `photographed_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_asset_model_organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto organization owning the row named by
        /// `photographed_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photographed_asset_model_organization_id: Option<::rosetta_uuid::Uuid>,
        /// Required role of the `photographed_asset` slot, absent with the
        /// slot.
        #[table_model(generated)]
        photographed_asset_slot_role_id: Option<String>,
        /// Namespace of `photograph_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `photograph` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `photograph_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `photograph` slot.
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
        /// Required role of the `photograph` slot.
        #[table_model(generated)]
        photograph_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `photographed_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        photographed_with_model_archived: bool,
        /// Archive state of the row named by `photographed_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        photographed_asset_model_archived: bool,
        /// Archive state of the row named by `photograph_model_id`.
        #[table_model(database_default)]
        #[infallible]
        photograph_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        photograph_procedure_templates::namespace_id,
        photograph_procedure_templates::id,
        photograph_procedure_templates::organization_namespace_id,
        photograph_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        photograph_procedure_templates::namespace_id,
        photograph_procedure_templates::id,
        photograph_procedure_templates::archived,
        photograph_procedure_templates::organization_namespace_id,
        photograph_procedure_templates::organization_id
    );
    impl ::diesel_builders::ValidateRecord<photograph_procedure_templates::table>
        for <photograph_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(photographed_asset_model_organization_namespace_id),
                Some(photographed_asset_model_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    photograph_procedure_templates::photographed_asset_model_organization_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    photograph_procedure_templates::photographed_asset_model_id,
                >>::may_get_column_ref(self),
            )
                && (*photographed_asset_model_organization_namespace_id).is_none()
                    != (*photographed_asset_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::photograph_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::photograph_procedure_templates::photographed_asset_model_organization_namespace_id::NAME,
                            crate::photograph_procedure_templates::photographed_asset_model_id::NAME,
                        ],
                        "(photographed_asset_model_organization_namespace_id IS NULL) = (photographed_asset_model_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(photographed_asset_model_organization_id),
                Some(photographed_asset_model_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    photograph_procedure_templates::photographed_asset_model_organization_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    photograph_procedure_templates::photographed_asset_model_id,
                >>::may_get_column_ref(self),
            ) && (*photographed_asset_model_organization_id).is_none()
                != (*photographed_asset_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::photograph_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::photograph_procedure_templates::photographed_asset_model_organization_id::NAME,
                            crate::photograph_procedure_templates::photographed_asset_model_id::NAME,
                        ],
                        "(photographed_asset_model_organization_id IS NULL) = (photographed_asset_model_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(photographed_asset_slot_id),
                Some(photographed_asset_slot_namespace_id),
                Some(photographed_asset_model_namespace_id),
                Some(photographed_asset_model_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    photograph_procedure_templates::photographed_asset_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    photograph_procedure_templates::photographed_asset_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    photograph_procedure_templates::photographed_asset_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    photograph_procedure_templates::photographed_asset_model_id,
                >>::may_get_column_ref(self),
            ) {
                if (*photographed_asset_slot_id).is_none()
                    != (*photographed_asset_slot_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::photograph_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::photograph_procedure_templates::photographed_asset_slot_id::NAME,
                                crate::photograph_procedure_templates::photographed_asset_slot_namespace_id::NAME,
                            ],
                            "(photographed_asset_slot_id IS NULL) = (photographed_asset_slot_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*photographed_asset_slot_id).is_none()
                    != (*photographed_asset_model_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::photograph_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::photograph_procedure_templates::photographed_asset_slot_id::NAME,
                                crate::photograph_procedure_templates::photographed_asset_model_namespace_id::NAME,
                            ],
                            "(photographed_asset_slot_id IS NULL) = (photographed_asset_model_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*photographed_asset_slot_id).is_none()
                    != (*photographed_asset_model_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::photograph_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::photograph_procedure_templates::photographed_asset_slot_id::NAME,
                                crate::photograph_procedure_templates::photographed_asset_model_id::NAME,
                            ],
                            "(photographed_asset_slot_id IS NULL) = (photographed_asset_model_id IS NULL)",
                        ),
                    );
                }
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for PhotographProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for PhotographProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for PhotographProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PhotographProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl PhotographProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PhotographProcedureTemplateKey {
            PhotographProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `photograph_procedure_templates`.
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
    pub struct PhotographProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `photograph_procedure_templates` row from one
    /// key on its builder.
    pub trait SetPhotographProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PhotographProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PhotographProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPhotographProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = photograph_procedure_templates::table>
            + ::diesel_builders::SetColumn<photograph_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<photograph_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PhotographProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<photograph_procedure_templates::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    /// Checks and sets the primary key of a `photograph_procedure_templates`
    /// row from one key on its builder.
    pub trait TrySetPhotographProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PhotographProcedureTemplateKey,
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
            key: PhotographProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = photograph_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<photograph_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<photograph_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<photograph_procedure_templates::id>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedure_templates::id,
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
            key: PhotographProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<photograph_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    impl From<PhotographProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: PhotographProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhotographProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PhotographProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PhotographProcedureTemplateKey>
        for (photograph_procedure_templates::namespace_id, photograph_procedure_templates::id)
    {
        type Output = <(
            photograph_procedure_templates::namespace_id,
            photograph_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PhotographProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `photograph_procedure_templates` the procedure runner renders.
    pub const PHOTOGRAPH_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "photograph_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "photographed_with",
                    role: procedure_like::shape::SlotRole::Instrument,
                    model_table_name: "camera_models",
                    slot_column: "photographed_with_slot_id",
                    model_column: "photographed_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "photographed_asset",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "physical_asset_models",
                    slot_column: "photographed_asset_slot_id",
                    model_column: "photographed_asset_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "photograph",
                    role: procedure_like::shape::SlotRole::Produced,
                    model_table_name: "photograph_models",
                    slot_column: "photograph_slot_id",
                    model_column: "photograph_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates,
        ::aps_camera_models::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates,
        ::aps_digital_asset_models::photograph_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates,
        ::aps_resources::resources
    );
}
pub use photograph_procedure_templates_model::*;
pub mod photograph_procedures_model {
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
    /// Recorded execution of a photograph template.
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photograph_procedure_template_namespace_id,
                photograph_procedure_template_id,
                photograph_procedure_template_organization_namespace_id,
                photograph_procedure_template_organization_id
            ),
            (
                ::aps_digital_asset_models::photograph_procedure_templates::namespace_id,
                ::aps_digital_asset_models::photograph_procedure_templates::id,
                ::aps_digital_asset_models::photograph_procedure_templates::organization_namespace_id,
                ::aps_digital_asset_models::photograph_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photograph_procedure_template_namespace_id,
                photograph_procedure_template_id,
                photograph_procedure_template_archived,
                photograph_procedure_template_organization_namespace_id,
                photograph_procedure_template_organization_id
            ),
            (
                ::aps_digital_asset_models::photograph_procedure_templates::namespace_id,
                ::aps_digital_asset_models::photograph_procedure_templates::id,
                ::aps_digital_asset_models::photograph_procedure_templates::archived,
                ::aps_digital_asset_models::photograph_procedure_templates::organization_namespace_id,
                ::aps_digital_asset_models::photograph_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = photograph_procedures)]
    pub struct PhotographProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `photograph_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `photograph_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `photograph_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `photograph_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        photograph_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for PhotographProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id> for PhotographProcedure {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PhotographProcedure {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PhotographProcedure {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PhotographProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PhotographProcedureKey {
            PhotographProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `photograph_procedures`.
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
    pub struct PhotographProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `photograph_procedures` row from one key on
    /// its builder.
    pub trait SetPhotographProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PhotographProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PhotographProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPhotographProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = photograph_procedures::table>
            + ::diesel_builders::SetColumn<photograph_procedures::namespace_id>
            + ::diesel_builders::SetColumn<photograph_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PhotographProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<photograph_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<photograph_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `photograph_procedures` row from
    /// one key on its builder.
    pub trait TrySetPhotographProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: PhotographProcedureKey,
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
            key: PhotographProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = photograph_procedures::table>
            + ::diesel_builders::TrySetColumn<photograph_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<photograph_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<photograph_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<photograph_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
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
            key: PhotographProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<photograph_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<photograph_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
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
    impl From<PhotographProcedureKey> for ::aps_procedure_templates::ProcedureKey {
        #[inline]
        fn from(key: PhotographProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhotographProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PhotographProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PhotographProcedureKey>
        for (photograph_procedures::namespace_id, photograph_procedures::id)
    {
        type Output = <(
            photograph_procedures::namespace_id,
            photograph_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PhotographProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for photograph_procedures::table {
        type ProcedureTemplateTable =
            aps_digital_asset_models::photograph_procedure_templates::table;
    }
    /// Shape of `photograph_procedures` the procedure runner renders.
    pub const PHOTOGRAPH_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "photograph_procedures",
            template_table_name: "photograph_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedures,
        ::aps_digital_asset_models::photograph_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedures,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedures,
        ::aps_resources::resources
    );
}
pub use photograph_procedures_model::*;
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
        aps_digital_asset_models::digital_assets
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_digital_asset_models::digital_assets::namespace_id,
                ::aps_digital_asset_models::digital_assets::id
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
                ::aps_digital_asset_models::photograph_models::namespace_id,
                ::aps_digital_asset_models::photograph_models::id,
                ::aps_digital_asset_models::photograph_models::organization_namespace_id,
                ::aps_digital_asset_models::photograph_models::organization_id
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
                ::aps_digital_asset_models::photograph_models::namespace_id,
                ::aps_digital_asset_models::photograph_models::id,
                ::aps_digital_asset_models::photograph_models::archived,
                ::aps_digital_asset_models::photograph_models::organization_namespace_id,
                ::aps_digital_asset_models::photograph_models::organization_id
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
        #[same_as(aps_digital_asset_models::digital_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_digital_asset_models::digital_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `photograph_model_id`.
        #[same_as(aps_digital_asset_models::digital_assets::digital_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Image model instantiated by this photograph.
        #[same_as(aps_digital_asset_models::digital_assets::digital_asset_model_id)]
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
        #[same_as(aps_digital_asset_models::digital_assets::archived)]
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
    impl ::diesel_builders::GetColumn<aps_digital_asset_models::digital_assets::namespace_id>
        for Photograph
    {
        fn get_column_ref(
            &self,
        ) -> &<photographs::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_digital_asset_models::digital_assets::id> for Photograph {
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
            + ::diesel_builders::SetColumn<::aps_digital_asset_models::digital_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_digital_asset_models::digital_assets::id>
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
            ::diesel_builders::SetColumn::<
                ::aps_digital_asset_models::digital_assets::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_digital_asset_models::digital_assets::id,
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
            + ::diesel_builders::TrySetColumn<
                ::aps_digital_asset_models::digital_assets::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_digital_asset_models::digital_assets::id>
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
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_digital_asset_models::digital_assets::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_digital_asset_models::digital_assets::id,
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
                ::aps_digital_asset_models::digital_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_digital_asset_models::digital_assets::id,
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
    impl From<PhotographKey> for ::aps_assets::AssetKey {
        #[inline]
        fn from(key: PhotographKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhotographKey> for ::aps_digital_asset_models::DigitalAssetKey {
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
    ::diesel::allow_tables_to_appear_in_same_query!(
        photographs,
        ::aps_digital_asset_models::digital_assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photographs,
        ::aps_digital_asset_models::photograph_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(photographs, ::aps_resources::resources);
}
pub use photographs_model::*;
