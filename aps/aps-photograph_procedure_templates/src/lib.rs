#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_photograph_procedure_templates;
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
            (photographed_with_model_namespace_id, photographed_with_model_id),
            (
                ::aps_commercial_products::camera_models::namespace_id,
                ::aps_commercial_products::camera_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (photographed_asset_model_namespace_id, photographed_asset_model_id),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (photograph_model_namespace_id, photograph_model_id),
            (
                ::aps_resources::photograph_models::namespace_id,
                ::aps_resources::photograph_models::id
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
                photographed_with_model_archived
            ),
            (
                ::aps_commercial_products::camera_models::namespace_id,
                ::aps_commercial_products::camera_models::id,
                ::aps_commercial_products::camera_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photographed_asset_model_namespace_id,
                photographed_asset_model_id,
                photographed_asset_model_archived
            ),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id,
                ::aps_physical_asset_models::physical_asset_models::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photograph_model_namespace_id,
                photograph_model_id,
                photograph_model_archived
            ),
            (
                ::aps_resources::photograph_models::namespace_id,
                ::aps_resources::photograph_models::id,
                ::aps_resources::photograph_models::archived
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
        photograph_procedure_templates::archived
    );
    impl ::diesel_builders::ValidateRecord<photograph_procedure_templates::table>
        for <photograph_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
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
        /// Returns the key of the `camera_models` row that foreign key
        /// `photograph_procedure_templates
        /// (photographed_with_model_namespace_id, photographed_with_model_id)
        /// REFERENCES camera_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn photographed_with_model_key(&self) -> ::aps_commercial_products::CameraModelKey {
            ::aps_commercial_products::CameraModelKey {
                namespace_id: self.photographed_with_model_namespace_id,
                id: self.photographed_with_model_id,
            }
        }
        /// Returns the key of the `physical_asset_models` row that foreign key
        /// `photograph_procedure_templates
        /// (photographed_asset_model_namespace_id, photographed_asset_model_id)
        /// REFERENCES physical_asset_models (namespace_id, id)` references, or
        /// `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn photographed_asset_model_key(
            &self,
        ) -> Option<::aps_physical_asset_models::PhysicalAssetModelKey> {
            Some(::aps_physical_asset_models::PhysicalAssetModelKey {
                namespace_id: self.photographed_asset_model_namespace_id?,
                id: self.photographed_asset_model_id?,
            })
        }
        /// Returns the key of the `photograph_models` row that foreign key
        /// `photograph_procedure_templates (photograph_model_namespace_id,
        /// photograph_model_id) REFERENCES photograph_models (namespace_id,
        /// id)` references.
        #[inline]
        #[must_use]
        pub fn photograph_model_key(&self) -> ::aps_resources::PhotographModelKey {
            ::aps_resources::PhotographModelKey {
                namespace_id: self.photograph_model_namespace_id,
                id: self.photograph_model_id,
            }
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
    /// Sets the `photographed_with_model_namespace_id,
    /// photographed_with_model_id` columns of a
    /// `photograph_procedure_templates` row from one key on its builder.
    pub trait SetPhotographProcedureTemplatePhotographedWithModelKey: Sized {
        /// Sets `photographed_with_model_namespace_id`,
        /// `photographed_with_model_id` from `key`.
        fn photographed_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::CameraModelKey,
        ) -> &mut Self;
        /// Sets `photographed_with_model_namespace_id`,
        /// `photographed_with_model_id` from `key`.
        #[inline]
        #[must_use]
        fn photographed_with_model_key(
            mut self,
            key: ::aps_commercial_products::CameraModelKey,
        ) -> Self {
            self.photographed_with_model_key_ref(key);
            self
        }
    }
    impl<T> SetPhotographProcedureTemplatePhotographedWithModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                photograph_procedure_templates::photographed_with_model_namespace_id,
            > + ::diesel_builders::SetColumn<photograph_procedure_templates::photographed_with_model_id>,
    {
        #[inline]
        fn photographed_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::CameraModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::photographed_with_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::photographed_with_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `photographed_with_model_namespace_id,
    /// photographed_with_model_id` columns of a
    /// `photograph_procedure_templates` row from one key on its builder.
    pub trait TrySetPhotographProcedureTemplatePhotographedWithModelKey: Sized {
        /// Checks and sets `photographed_with_model_namespace_id`,
        /// `photographed_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_photographed_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::CameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `photographed_with_model_namespace_id`,
        /// `photographed_with_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_photographed_with_model_key(
            mut self,
            key: ::aps_commercial_products::CameraModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_photographed_with_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographProcedureTemplatePhotographedWithModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                photograph_procedure_templates::photographed_with_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                photograph_procedure_templates::photographed_with_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::photographed_with_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::photographed_with_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_photographed_with_model_key_ref(
            &mut self,
            key: ::aps_commercial_products::CameraModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::photographed_with_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::photographed_with_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `photographed_asset_model_namespace_id,
    /// photographed_asset_model_id` columns of a
    /// `photograph_procedure_templates` row from one key on its builder.
    pub trait SetPhotographProcedureTemplatePhotographedAssetModelKey: Sized {
        /// Sets `photographed_asset_model_namespace_id`,
        /// `photographed_asset_model_id` from `key`.
        fn photographed_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> &mut Self;
        /// Sets `photographed_asset_model_namespace_id`,
        /// `photographed_asset_model_id` from `key`.
        #[inline]
        #[must_use]
        fn photographed_asset_model_key(
            mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Self {
            self.photographed_asset_model_key_ref(key);
            self
        }
    }
    impl<T> SetPhotographProcedureTemplatePhotographedAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                photograph_procedure_templates::photographed_asset_model_namespace_id,
            > + ::diesel_builders::SetColumn<
                photograph_procedure_templates::photographed_asset_model_id,
            >,
    {
        #[inline]
        fn photographed_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::photographed_asset_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::photographed_asset_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `photographed_asset_model_namespace_id,
    /// photographed_asset_model_id` columns of a
    /// `photograph_procedure_templates` row from one key on its builder.
    pub trait TrySetPhotographProcedureTemplatePhotographedAssetModelKey: Sized {
        /// Checks and sets `photographed_asset_model_namespace_id`,
        /// `photographed_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_photographed_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `photographed_asset_model_namespace_id`,
        /// `photographed_asset_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_photographed_asset_model_key(
            mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_photographed_asset_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographProcedureTemplatePhotographedAssetModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                photograph_procedure_templates::photographed_asset_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<
                photograph_procedure_templates::photographed_asset_model_id,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::photographed_asset_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::photographed_asset_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_photographed_asset_model_key_ref(
            &mut self,
            key: ::aps_physical_asset_models::PhysicalAssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::photographed_asset_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::photographed_asset_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    /// Sets the `photograph_model_namespace_id, photograph_model_id` columns of
    /// a `photograph_procedure_templates` row from one key on its builder.
    pub trait SetPhotographProcedureTemplatePhotographModelKey: Sized {
        /// Sets `photograph_model_namespace_id`, `photograph_model_id` from
        /// `key`.
        fn photograph_model_key_ref(
            &mut self,
            key: ::aps_resources::PhotographModelKey,
        ) -> &mut Self;
        /// Sets `photograph_model_namespace_id`, `photograph_model_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn photograph_model_key(mut self, key: ::aps_resources::PhotographModelKey) -> Self {
            self.photograph_model_key_ref(key);
            self
        }
    }
    impl<T> SetPhotographProcedureTemplatePhotographModelKey for T
    where
        T: ::diesel_builders::SetColumn<
                photograph_procedure_templates::photograph_model_namespace_id,
            > + ::diesel_builders::SetColumn<photograph_procedure_templates::photograph_model_id>,
    {
        #[inline]
        fn photograph_model_key_ref(
            &mut self,
            key: ::aps_resources::PhotographModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::photograph_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                photograph_procedure_templates::photograph_model_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `photograph_model_namespace_id, photograph_model_id`
    /// columns of a `photograph_procedure_templates` row from one key on its
    /// builder.
    pub trait TrySetPhotographProcedureTemplatePhotographModelKey: Sized {
        /// Checks and sets `photograph_model_namespace_id`,
        /// `photograph_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_photograph_model_key_ref(
            &mut self,
            key: ::aps_resources::PhotographModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `photograph_model_namespace_id`,
        /// `photograph_model_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_photograph_model_key(
            mut self,
            key: ::aps_resources::PhotographModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_photograph_model_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographProcedureTemplatePhotographModelKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                photograph_procedure_templates::photograph_model_namespace_id,
            > + ::diesel_builders::TrySetColumn<photograph_procedure_templates::photograph_model_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::photograph_model_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedure_templates::photograph_model_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_photograph_model_key_ref(
            &mut self,
            key: ::aps_resources::PhotographModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::photograph_model_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                photograph_procedure_templates::photograph_model_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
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
        ::aps_commercial_products::camera_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates,
        ::aps_resources::photograph_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedure_templates,
        ::aps_physical_asset_models::physical_asset_models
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
    #[table_model(ancestors(aps_resources::resources, aps_procedures::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedures::procedures::namespace_id,
                ::aps_procedures::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photograph_procedure_template_namespace_id,
                photograph_procedure_template_id
            ),
            (
                ::aps_photograph_procedure_templates::photograph_procedure_templates::namespace_id,
                ::aps_photograph_procedure_templates::photograph_procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                photograph_procedure_template_namespace_id,
                photograph_procedure_template_id,
                photograph_procedure_template_archived
            ),
            (
                ::aps_photograph_procedure_templates::photograph_procedure_templates::namespace_id,
                ::aps_photograph_procedure_templates::photograph_procedure_templates::id,
                ::aps_photograph_procedure_templates::photograph_procedure_templates::archived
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
        #[same_as(aps_procedures::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedures::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `photograph_procedure_template_id`.
        #[same_as(aps_procedures::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedures::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedures::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedures::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by
        /// `photograph_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        photograph_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_procedures::procedures::namespace_id>
        for PhotographProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<photograph_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedures::procedures::id> for PhotographProcedure {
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
        /// Returns the key of the `photograph_procedure_templates` row that
        /// foreign key `photograph_procedures
        /// (photograph_procedure_template_namespace_id,
        /// photograph_procedure_template_id) REFERENCES
        /// photograph_procedure_templates (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn photograph_procedure_template_key(
            &self,
        ) -> ::aps_photograph_procedure_templates::PhotographProcedureTemplateKey {
            ::aps_photograph_procedure_templates::PhotographProcedureTemplateKey {
                namespace_id: self.photograph_procedure_template_namespace_id,
                id: self.photograph_procedure_template_id,
            }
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
            + ::diesel_builders::SetColumn<::aps_procedures::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedures::procedures::id>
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
            ::diesel_builders::SetColumn::<::aps_procedures::procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_procedures::procedures::id>::set_column(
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
            + ::diesel_builders::TrySetColumn<::aps_procedures::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedures::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<photograph_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<photograph_procedures::id>>::Error>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedures::procedures::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_procedures::procedures::id>>::Error>,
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
                ::aps_procedures::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_procedures::procedures::id>::try_set_column(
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
    impl From<PhotographProcedureKey> for ::aps_procedures::ProcedureKey {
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
    /// Sets the `photograph_procedure_template_namespace_id,
    /// photograph_procedure_template_id` columns of a `photograph_procedures`
    /// row from one key on its builder.
    pub trait SetPhotographProcedurePhotographProcedureTemplateKey: Sized {
        /// Sets `photograph_procedure_template_namespace_id`,
        /// `photograph_procedure_template_id` from `key`.
        fn photograph_procedure_template_key_ref(
            &mut self,
            key: ::aps_photograph_procedure_templates::PhotographProcedureTemplateKey,
        ) -> &mut Self;
        /// Sets `photograph_procedure_template_namespace_id`,
        /// `photograph_procedure_template_id` from `key`.
        #[inline]
        #[must_use]
        fn photograph_procedure_template_key(
            mut self,
            key: ::aps_photograph_procedure_templates::PhotographProcedureTemplateKey,
        ) -> Self {
            self.photograph_procedure_template_key_ref(key);
            self
        }
    }
    impl<T> SetPhotographProcedurePhotographProcedureTemplateKey for T
    where
        T: ::diesel_builders::SetColumn<
                photograph_procedures::photograph_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<photograph_procedures::photograph_procedure_template_id>,
    {
        #[inline]
        fn photograph_procedure_template_key_ref(
            &mut self,
            key: ::aps_photograph_procedure_templates::PhotographProcedureTemplateKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                photograph_procedures::photograph_procedure_template_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                photograph_procedures::photograph_procedure_template_id,
            >::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `photograph_procedure_template_namespace_id,
    /// photograph_procedure_template_id` columns of a `photograph_procedures`
    /// row from one key on its builder.
    pub trait TrySetPhotographProcedurePhotographProcedureTemplateKey: Sized {
        /// Checks and sets `photograph_procedure_template_namespace_id`,
        /// `photograph_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_photograph_procedure_template_key_ref(
            &mut self,
            key: ::aps_photograph_procedure_templates::PhotographProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `photograph_procedure_template_namespace_id`,
        /// `photograph_procedure_template_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_photograph_procedure_template_key(
            mut self,
            key: ::aps_photograph_procedure_templates::PhotographProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_photograph_procedure_template_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetPhotographProcedurePhotographProcedureTemplateKey for T
    where
        T: ::diesel_builders::TrySetColumn<
                photograph_procedures::photograph_procedure_template_namespace_id,
            > + ::diesel_builders::TrySetColumn<photograph_procedures::photograph_procedure_template_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedures::photograph_procedure_template_namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                photograph_procedures::photograph_procedure_template_id,
            >>::Error,
        >,
    {
        #[inline]
        fn try_photograph_procedure_template_key_ref(
            &mut self,
            key: ::aps_photograph_procedure_templates::PhotographProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                photograph_procedures::photograph_procedure_template_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                photograph_procedures::photograph_procedure_template_id,
            >::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl procedure_like::ProcedureTableLike for photograph_procedures::table {
        type ProcedureTemplateTable =
            aps_photograph_procedure_templates::photograph_procedure_templates::table;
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
        ::aps_photograph_procedure_templates::photograph_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedures,
        ::aps_procedures::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        photograph_procedures,
        ::aps_resources::resources
    );
}
pub use photograph_procedures_model::*;
