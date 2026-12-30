#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_model_property_declarations;
pub mod asset_property_values_model {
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
    /// A value of a property of an asset, holding from an instant, at a
    /// version, typed on the asset or written by a variable of a run.
    #[table_model(ancestors(aps_values::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(asset_namespace_id, asset_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (asset_namespace_id, asset_id, organization_namespace_id, organization_id),
            (
                ::aps_assets::assets::namespace_id,
                ::aps_assets::assets::id,
                ::aps_assets::assets::organization_namespace_id,
                ::aps_assets::assets::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                declaration_model_namespace_id,
                declaration_model_id,
                declaration_namespace_id,
                declaration_id
            ),
            (
                ::aps_model_property_declarations::model_property_declarations::model_namespace_id,
                ::aps_model_property_declarations::model_property_declarations::model_id,
                ::aps_model_property_declarations::model_property_declarations::namespace_id,
                ::aps_model_property_declarations::model_property_declarations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                declaration_model_namespace_id,
                declaration_model_id,
                declaration_namespace_id,
                declaration_id
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                writing_procedure_namespace_id,
                writing_procedure_id,
                writing_procedure_template_namespace_id,
                writing_procedure_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_statuses::procedures::namespace_id,
                ::aps_procedure_statuses::procedures::id,
                ::aps_procedure_statuses::procedures::procedure_template_namespace_id,
                ::aps_procedure_statuses::procedures::procedure_template_id,
                ::aps_procedure_statuses::procedures::organization_namespace_id,
                ::aps_procedure_statuses::procedures::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                writing_procedure_template_namespace_id,
                writing_procedure_template_id,
                writing_variable_namespace_id,
                writing_variable_id
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id
            )
        )
    )]
    #[table_model(default(
        aps_values::values::table_name_id,
        ::aps_public_table_kind::TableKind::AssetPropertyValues
    ))]
    #[diesel(table_name = asset_property_values)]
    pub struct AssetPropertyValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `asset_property_values`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Archive state copied from the value this row specialises.
        #[same_as(aps_values::values::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Namespace of `organization_id`.
        #[same_as(aps_values::values::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the asset.
        #[same_as(aps_values::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Asset the value is a property of, which owns it.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Namespace of `declaration_id`.
        #[same_as(aps_values::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_namespace_id: ::rosetta_uuid::Uuid,
        /// Property the value is a value of, declared by the model of the asset
        /// or a model above it.
        #[same_as(aps_values::values::declaration_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_id: ::rosetta_uuid::Uuid,
        /// Namespace of `declaration_model_id`.
        #[same_as(aps_values::values::declaration_owner_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model declaring the property.
        #[same_as(aps_values::values::declaration_owner_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_model_id: ::rosetta_uuid::Uuid,
        /// Instant from which the value holds.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        holds_from: ::rosetta_utc::TimestampUTC,
        /// Version of the value holding from `holds_from`, one more for each
        /// correction.
        #[infallible]
        version: i32,
        /// Namespace of `writing_procedure_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        writing_procedure_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Run whose variable wrote the value, absent for a value typed on the
        /// asset.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        writing_procedure_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `writing_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        writing_procedure_template_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Template of the writing run.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        writing_procedure_template_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `writing_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        writing_variable_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Variable of the writing run that wrote the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        writing_variable_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        asset_property_values::asset_namespace_id,
        asset_property_values::asset_id,
        asset_property_values::declaration_namespace_id,
        asset_property_values::declaration_id,
        asset_property_values::holds_from,
        asset_property_values::version,
        asset_property_values::organization_namespace_id,
        asset_property_values::organization_id
    );
    impl ::diesel_builders::ValidateRecord<asset_property_values::table>
        for <asset_property_values::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(writing_procedure_namespace_id),
                Some(writing_procedure_id),
                Some(writing_procedure_template_namespace_id),
                Some(writing_procedure_template_id),
                Some(writing_variable_namespace_id),
                Some(writing_variable_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    asset_property_values::writing_procedure_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_property_values::writing_procedure_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_property_values::writing_procedure_template_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_property_values::writing_procedure_template_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_property_values::writing_variable_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_property_values::writing_variable_id,
                >>::may_get_column_ref(self),
            ) {
                if (*writing_procedure_namespace_id).is_none() != (*writing_procedure_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::asset_property_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::asset_property_values::writing_procedure_namespace_id::NAME,
                                crate::asset_property_values::writing_procedure_id::NAME,
                            ],
                            "(writing_procedure_namespace_id IS NULL) = (writing_procedure_id IS NULL)",
                        ),
                    );
                }
                if (*writing_procedure_id).is_none()
                    != (*writing_procedure_template_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::asset_property_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::asset_property_values::writing_procedure_id::NAME,
                                crate::asset_property_values::writing_procedure_template_namespace_id::NAME,
                            ],
                            "(writing_procedure_id IS NULL) = (writing_procedure_template_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*writing_procedure_template_namespace_id).is_none()
                    != (*writing_procedure_template_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::asset_property_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::asset_property_values::writing_procedure_template_namespace_id::NAME,
                                crate::asset_property_values::writing_procedure_template_id::NAME,
                            ],
                            "(writing_procedure_template_namespace_id IS NULL) = (writing_procedure_template_id IS NULL)",
                        ),
                    );
                }
                if (*writing_procedure_template_id).is_none()
                    != (*writing_variable_namespace_id).is_none()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::asset_property_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::asset_property_values::writing_procedure_template_id::NAME,
                                crate::asset_property_values::writing_variable_namespace_id::NAME,
                            ],
                            "(writing_procedure_template_id IS NULL) = (writing_variable_namespace_id IS NULL)",
                        ),
                    );
                }
                if (*writing_variable_namespace_id).is_none() != (*writing_variable_id).is_none() {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::asset_property_values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::asset_property_values::writing_variable_namespace_id::NAME,
                                crate::asset_property_values::writing_variable_id::NAME,
                            ],
                            "(writing_variable_namespace_id IS NULL) = (writing_variable_id IS NULL)",
                        ),
                    );
                }
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::resource_namespace_id>
        for AssetPropertyValue
    {
        fn get_column_ref(
            &self,
        ) -> &<asset_property_values::asset_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.asset_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::resource_id> for AssetPropertyValue {
        fn get_column_ref(
            &self,
        ) -> &<asset_property_values::asset_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.asset_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::namespace_id> for AssetPropertyValue {
        fn get_column_ref(
            &self,
        ) -> &<asset_property_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::id> for AssetPropertyValue {
        fn get_column_ref(
            &self,
        ) -> &<asset_property_values::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl AssetPropertyValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetPropertyValueKey {
            AssetPropertyValueKey {
                asset_namespace_id: self.asset_namespace_id,
                asset_id: self.asset_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        /// Returns the key of the `model_property_declarations` row that
        /// foreign key `asset_property_values (declaration_model_namespace_id,
        /// declaration_model_id, declaration_namespace_id, declaration_id)
        /// REFERENCES model_property_declarations (model_namespace_id,
        /// model_id, namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn model_property_declaration_key(
            &self,
        ) -> ::aps_model_property_declarations::ModelPropertyDeclarationKey {
            ::aps_model_property_declarations::ModelPropertyDeclarationKey {
                model_namespace_id: self.declaration_model_namespace_id,
                model_id: self.declaration_model_id,
                namespace_id: self.declaration_namespace_id,
                id: self.declaration_id,
            }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `asset_property_values (declaration_model_namespace_id,
        /// declaration_model_id, declaration_namespace_id, declaration_id)
        /// REFERENCES value_declarations (owner_namespace_id, owner_id,
        /// namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn value_declaration_key(&self) -> ::aps_value_declarations::ValueDeclarationKey {
            ::aps_value_declarations::ValueDeclarationKey {
                owner_namespace_id: self.declaration_model_namespace_id,
                owner_id: self.declaration_model_id,
                namespace_id: self.declaration_namespace_id,
                id: self.declaration_id,
            }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `asset_property_values (writing_procedure_template_namespace_id,
        /// writing_procedure_template_id, writing_variable_namespace_id,
        /// writing_variable_id) REFERENCES value_declarations
        /// (owner_namespace_id, owner_id, namespace_id, id)` references, or
        /// `None` while one of its columns is null.
        #[inline]
        #[must_use]
        pub fn writing_variable_key(
            &self,
        ) -> Option<::aps_value_declarations::ValueDeclarationKey> {
            Some(::aps_value_declarations::ValueDeclarationKey {
                owner_namespace_id: self.writing_procedure_template_namespace_id?,
                owner_id: self.writing_procedure_template_id?,
                namespace_id: self.writing_variable_namespace_id?,
                id: self.writing_variable_id?,
            })
        }
    }
    /// The primary key of a row of `asset_property_values`.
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
    pub struct AssetPropertyValueKey {
        /// The `asset_namespace_id` column of the key.
        pub asset_namespace_id: ::rosetta_uuid::Uuid,
        /// The `asset_id` column of the key.
        pub asset_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_property_values` row from one key on
    /// its builder.
    pub trait SetAssetPropertyValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetPropertyValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetPropertyValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetPropertyValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_property_values::table>
            + ::diesel_builders::SetColumn<asset_property_values::asset_namespace_id>
            + ::diesel_builders::SetColumn<asset_property_values::asset_id>
            + ::diesel_builders::SetColumn<asset_property_values::namespace_id>
            + ::diesel_builders::SetColumn<asset_property_values::id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_id>
            + ::diesel_builders::SetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetPropertyValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_property_values::asset_namespace_id>::set_column(
                self,
                key.asset_namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_property_values::asset_id>::set_column(
                self,
                key.asset_id,
            );
            ::diesel_builders::SetColumn::<asset_property_values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_property_values::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_values::values::resource_namespace_id>::set_column(
                self,
                key.asset_namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::resource_id>::set_column(
                self,
                key.asset_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::id>::set_column(self, key.id);
            self
        }
    }
    impl From<AssetPropertyValueKey> for ::aps_values::ValueKey {
        #[inline]
        fn from(key: AssetPropertyValueKey) -> Self {
            Self {
                resource_namespace_id: key.asset_namespace_id,
                resource_id: key.asset_id,
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetPropertyValueKey>
        for (
            asset_property_values::asset_namespace_id,
            asset_property_values::asset_id,
            asset_property_values::namespace_id,
            asset_property_values::id,
        )
    {
        type Output = <(
            asset_property_values::asset_namespace_id,
            asset_property_values::asset_id,
            asset_property_values::namespace_id,
            asset_property_values::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AssetPropertyValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.asset_namespace_id, key.asset_id, key.namespace_id, key.id),
            )
        }
    }
    /// Sets the `declaration_model_namespace_id, declaration_model_id,
    /// declaration_namespace_id, declaration_id` columns of a
    /// `asset_property_values` row from one key on its builder.
    pub trait SetAssetPropertyValueModelPropertyDeclarationKey: Sized {
        /// Sets `declaration_model_namespace_id`, `declaration_model_id`,
        /// `declaration_namespace_id`, `declaration_id` from `key`.
        fn model_property_declaration_key_ref(
            &mut self,
            key: ::aps_model_property_declarations::ModelPropertyDeclarationKey,
        ) -> &mut Self;
        /// Sets `declaration_model_namespace_id`, `declaration_model_id`,
        /// `declaration_namespace_id`, `declaration_id` from `key`.
        #[inline]
        #[must_use]
        fn model_property_declaration_key(
            mut self,
            key: ::aps_model_property_declarations::ModelPropertyDeclarationKey,
        ) -> Self {
            self.model_property_declaration_key_ref(key);
            self
        }
    }
    impl<T> SetAssetPropertyValueModelPropertyDeclarationKey for T
    where
        T: ::diesel_builders::SetColumn<asset_property_values::declaration_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_property_values::declaration_model_id>
            + ::diesel_builders::SetColumn<asset_property_values::declaration_namespace_id>
            + ::diesel_builders::SetColumn<asset_property_values::declaration_id>,
    {
        #[inline]
        fn model_property_declaration_key_ref(
            &mut self,
            key: ::aps_model_property_declarations::ModelPropertyDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_property_values::declaration_model_namespace_id,
            >::set_column(self, key.model_namespace_id);
            ::diesel_builders::SetColumn::<asset_property_values::declaration_model_id>::set_column(
                self,
                key.model_id,
            );
            ::diesel_builders::SetColumn::<
                asset_property_values::declaration_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<asset_property_values::declaration_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `declaration_model_namespace_id, declaration_model_id,
    /// declaration_namespace_id, declaration_id` columns of a
    /// `asset_property_values` row from one key on its builder.
    pub trait SetAssetPropertyValueValueDeclarationKey: Sized {
        /// Sets `declaration_model_namespace_id`, `declaration_model_id`,
        /// `declaration_namespace_id`, `declaration_id` from `key`.
        fn value_declaration_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `declaration_model_namespace_id`, `declaration_model_id`,
        /// `declaration_namespace_id`, `declaration_id` from `key`.
        #[inline]
        #[must_use]
        fn value_declaration_key(
            mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> Self {
            self.value_declaration_key_ref(key);
            self
        }
    }
    impl<T> SetAssetPropertyValueValueDeclarationKey for T
    where
        T: ::diesel_builders::SetColumn<asset_property_values::declaration_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_property_values::declaration_model_id>
            + ::diesel_builders::SetColumn<asset_property_values::declaration_namespace_id>
            + ::diesel_builders::SetColumn<asset_property_values::declaration_id>,
    {
        #[inline]
        fn value_declaration_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_property_values::declaration_model_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<asset_property_values::declaration_model_id>::set_column(
                self,
                key.owner_id,
            );
            ::diesel_builders::SetColumn::<
                asset_property_values::declaration_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<asset_property_values::declaration_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `writing_procedure_template_namespace_id,
    /// writing_procedure_template_id, writing_variable_namespace_id,
    /// writing_variable_id` columns of a `asset_property_values` row from one
    /// key on its builder.
    pub trait SetAssetPropertyValueWritingVariableKey: Sized {
        /// Sets `writing_procedure_template_namespace_id`,
        /// `writing_procedure_template_id`, `writing_variable_namespace_id`,
        /// `writing_variable_id` from `key`.
        fn writing_variable_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `writing_procedure_template_namespace_id`,
        /// `writing_procedure_template_id`, `writing_variable_namespace_id`,
        /// `writing_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn writing_variable_key(
            mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> Self {
            self.writing_variable_key_ref(key);
            self
        }
    }
    impl<T> SetAssetPropertyValueWritingVariableKey for T
    where
        T: ::diesel_builders::SetColumn<
                asset_property_values::writing_procedure_template_namespace_id,
            > + ::diesel_builders::SetColumn<asset_property_values::writing_procedure_template_id>
            + ::diesel_builders::SetColumn<asset_property_values::writing_variable_namespace_id>
            + ::diesel_builders::SetColumn<asset_property_values::writing_variable_id>,
    {
        #[inline]
        fn writing_variable_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_property_values::writing_procedure_template_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                asset_property_values::writing_procedure_template_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                asset_property_values::writing_variable_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<asset_property_values::writing_variable_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_property_values, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_property_values,
        ::aps_model_property_declarations::model_property_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_property_values,
        ::aps_procedure_statuses::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_property_values,
        ::aps_value_declarations::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(asset_property_values, ::aps_values::values);
}
pub use asset_property_values_model::*;
pub mod model_property_declarations_model {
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
    /// A property a model declares for itself or for its assets.
    #[table_model(ancestors(aps_value_declarations::value_declarations))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(model_namespace_id, model_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (model_namespace_id, model_id, organization_namespace_id, organization_id),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id,
                ::aps_asset_models::asset_models::organization_namespace_id,
                ::aps_asset_models::asset_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_value_declarations::value_declarations::table_name_id,
        ::aps_public_table_kind::TableKind::ModelPropertyDeclarations
    ))]
    #[diesel(table_name = model_property_declarations)]
    pub struct ModelPropertyDeclaration {
        /// Namespace of `model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model declaring the property, which owns the declaration.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        model_id: ::rosetta_uuid::Uuid,
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the declaration this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `model_property_declarations`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Archive state copied from the declaration this row specialises.
        #[same_as(aps_value_declarations::value_declarations::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Namespace of `organization_id`.
        #[same_as(aps_value_declarations::value_declarations::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the model.
        #[same_as(aps_value_declarations::value_declarations::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Name of the property.
        name: String,
        /// What the property describes.
        description: Option<String>,
        /// Whether each asset of the model holds its own value.
        #[table_model(database_default)]
        #[infallible]
        applies_to_assets: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        model_property_declarations::model_namespace_id,
        model_property_declarations::model_id,
        model_property_declarations::name,
        model_property_declarations::organization_namespace_id,
        model_property_declarations::organization_id
    );
    impl ::diesel_builders::ValidateColumn<model_property_declarations::name>
        for <model_property_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::model_property_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::model_property_declarations::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 255usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::model_property_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::model_property_declarations::name::NAME,
                        255usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<model_property_declarations::description>
        for <model_property_declarations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::model_property_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::model_property_declarations::description::NAME,
                    ),
                );
            }
            if description.chars().count() > 8192usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::model_property_declarations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::model_property_declarations::description::NAME,
                        8192usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::owner_namespace_id>
        for ModelPropertyDeclaration
    {
        fn get_column_ref(
            &self,
        ) -> &<model_property_declarations::model_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.model_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::owner_id>
        for ModelPropertyDeclaration
    {
        fn get_column_ref(
            &self,
        ) -> &<model_property_declarations::model_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.model_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::namespace_id>
        for ModelPropertyDeclaration
    {
        fn get_column_ref(
            &self,
        ) -> &<model_property_declarations::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_value_declarations::value_declarations::id>
        for ModelPropertyDeclaration
    {
        fn get_column_ref(
            &self,
        ) -> &<model_property_declarations::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ModelPropertyDeclaration {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ModelPropertyDeclarationKey {
            ModelPropertyDeclarationKey {
                model_namespace_id: self.model_namespace_id,
                model_id: self.model_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
    }
    /// The primary key of a row of `model_property_declarations`.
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
    pub struct ModelPropertyDeclarationKey {
        /// The `model_namespace_id` column of the key.
        pub model_namespace_id: ::rosetta_uuid::Uuid,
        /// The `model_id` column of the key.
        pub model_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `model_property_declarations` row from one key
    /// on its builder.
    pub trait SetModelPropertyDeclarationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ModelPropertyDeclarationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ModelPropertyDeclarationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetModelPropertyDeclarationKey for T
    where
        T: ::diesel::associations::HasTable<Table = model_property_declarations::table>
            + ::diesel_builders::SetColumn<model_property_declarations::model_namespace_id>
            + ::diesel_builders::SetColumn<model_property_declarations::model_id>
            + ::diesel_builders::SetColumn<model_property_declarations::namespace_id>
            + ::diesel_builders::SetColumn<model_property_declarations::id>
            + ::diesel_builders::SetColumn<
                ::aps_value_declarations::value_declarations::owner_namespace_id,
            > + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::owner_id>
            + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::namespace_id>
            + ::diesel_builders::SetColumn<::aps_value_declarations::value_declarations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ModelPropertyDeclarationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                model_property_declarations::model_namespace_id,
            >::set_column(self, key.model_namespace_id);
            ::diesel_builders::SetColumn::<model_property_declarations::model_id>::set_column(
                self,
                key.model_id,
            );
            ::diesel_builders::SetColumn::<model_property_declarations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<model_property_declarations::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::owner_namespace_id,
            >::set_column(self, key.model_namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::owner_id,
            >::set_column(self, key.model_id);
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_value_declarations::value_declarations::id,
            >::set_column(self, key.id);
            self
        }
    }
    impl From<ModelPropertyDeclarationKey> for ::aps_value_declarations::ValueDeclarationKey {
        #[inline]
        fn from(key: ModelPropertyDeclarationKey) -> Self {
            Self {
                owner_namespace_id: key.model_namespace_id,
                owner_id: key.model_id,
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<ModelPropertyDeclarationKey>
        for (
            model_property_declarations::model_namespace_id,
            model_property_declarations::model_id,
            model_property_declarations::namespace_id,
            model_property_declarations::id,
        )
    {
        type Output = <(
            model_property_declarations::model_namespace_id,
            model_property_declarations::model_id,
            model_property_declarations::namespace_id,
            model_property_declarations::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ModelPropertyDeclarationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.model_namespace_id, key.model_id, key.namespace_id, key.id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_declarations,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_declarations,
        ::aps_value_declarations::value_declarations
    );
}
pub use model_property_declarations_model::*;
pub mod model_property_values_model {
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
    /// A value of a property for a model and the models below it, unless one of
    /// them holds its own.
    #[table_model(ancestors(aps_values::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(asset_model_namespace_id, asset_model_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                asset_model_namespace_id,
                asset_model_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id,
                ::aps_asset_models::asset_models::organization_namespace_id,
                ::aps_asset_models::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                declaration_model_namespace_id,
                declaration_model_id,
                declaration_namespace_id,
                declaration_id
            ),
            (
                ::aps_model_property_declarations::model_property_declarations::model_namespace_id,
                ::aps_model_property_declarations::model_property_declarations::model_id,
                ::aps_model_property_declarations::model_property_declarations::namespace_id,
                ::aps_model_property_declarations::model_property_declarations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                declaration_model_namespace_id,
                declaration_model_id,
                declaration_namespace_id,
                declaration_id
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id
            )
        )
    )]
    #[table_model(default(
        aps_values::values::table_name_id,
        ::aps_public_table_kind::TableKind::ModelPropertyValues
    ))]
    #[diesel(table_name = model_property_values)]
    pub struct ModelPropertyValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `model_property_values`, the table of this row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Archive state copied from the value this row specialises.
        #[same_as(aps_values::values::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Namespace of `organization_id`.
        #[same_as(aps_values::values::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the model.
        #[same_as(aps_values::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model the value is a property of, which owns it.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `declaration_id`.
        #[same_as(aps_values::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_namespace_id: ::rosetta_uuid::Uuid,
        /// Property the value is a value of, declared by the model or a model
        /// above it.
        #[same_as(aps_values::values::declaration_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_id: ::rosetta_uuid::Uuid,
        /// Namespace of `declaration_model_id`.
        #[same_as(aps_values::values::declaration_owner_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model declaring the property.
        #[same_as(aps_values::values::declaration_owner_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_model_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        model_property_values::asset_model_namespace_id,
        model_property_values::asset_model_id,
        model_property_values::declaration_namespace_id,
        model_property_values::declaration_id,
        model_property_values::organization_namespace_id,
        model_property_values::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_values::values::resource_namespace_id>
        for ModelPropertyValue
    {
        fn get_column_ref(
            &self,
        ) -> &<model_property_values::asset_model_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.asset_model_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::resource_id> for ModelPropertyValue {
        fn get_column_ref(
            &self,
        ) -> &<model_property_values::asset_model_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.asset_model_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::namespace_id> for ModelPropertyValue {
        fn get_column_ref(
            &self,
        ) -> &<model_property_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::id> for ModelPropertyValue {
        fn get_column_ref(
            &self,
        ) -> &<model_property_values::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ModelPropertyValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ModelPropertyValueKey {
            ModelPropertyValueKey {
                asset_model_namespace_id: self.asset_model_namespace_id,
                asset_model_id: self.asset_model_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        /// Returns the key of the `model_property_declarations` row that
        /// foreign key `model_property_values (declaration_model_namespace_id,
        /// declaration_model_id, declaration_namespace_id, declaration_id)
        /// REFERENCES model_property_declarations (model_namespace_id,
        /// model_id, namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn model_property_declaration_key(
            &self,
        ) -> ::aps_model_property_declarations::ModelPropertyDeclarationKey {
            ::aps_model_property_declarations::ModelPropertyDeclarationKey {
                model_namespace_id: self.declaration_model_namespace_id,
                model_id: self.declaration_model_id,
                namespace_id: self.declaration_namespace_id,
                id: self.declaration_id,
            }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `model_property_values (declaration_model_namespace_id,
        /// declaration_model_id, declaration_namespace_id, declaration_id)
        /// REFERENCES value_declarations (owner_namespace_id, owner_id,
        /// namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn value_declaration_key(&self) -> ::aps_value_declarations::ValueDeclarationKey {
            ::aps_value_declarations::ValueDeclarationKey {
                owner_namespace_id: self.declaration_model_namespace_id,
                owner_id: self.declaration_model_id,
                namespace_id: self.declaration_namespace_id,
                id: self.declaration_id,
            }
        }
    }
    /// The primary key of a row of `model_property_values`.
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
    pub struct ModelPropertyValueKey {
        /// The `asset_model_namespace_id` column of the key.
        pub asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// The `asset_model_id` column of the key.
        pub asset_model_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `model_property_values` row from one key on
    /// its builder.
    pub trait SetModelPropertyValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ModelPropertyValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ModelPropertyValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetModelPropertyValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = model_property_values::table>
            + ::diesel_builders::SetColumn<model_property_values::asset_model_namespace_id>
            + ::diesel_builders::SetColumn<model_property_values::asset_model_id>
            + ::diesel_builders::SetColumn<model_property_values::namespace_id>
            + ::diesel_builders::SetColumn<model_property_values::id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_id>
            + ::diesel_builders::SetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ModelPropertyValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                model_property_values::asset_model_namespace_id,
            >::set_column(self, key.asset_model_namespace_id);
            ::diesel_builders::SetColumn::<model_property_values::asset_model_id>::set_column(
                self,
                key.asset_model_id,
            );
            ::diesel_builders::SetColumn::<model_property_values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<model_property_values::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_values::values::resource_namespace_id>::set_column(
                self,
                key.asset_model_namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::resource_id>::set_column(
                self,
                key.asset_model_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::id>::set_column(self, key.id);
            self
        }
    }
    impl From<ModelPropertyValueKey> for ::aps_values::ValueKey {
        #[inline]
        fn from(key: ModelPropertyValueKey) -> Self {
            Self {
                resource_namespace_id: key.asset_model_namespace_id,
                resource_id: key.asset_model_id,
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<ModelPropertyValueKey>
        for (
            model_property_values::asset_model_namespace_id,
            model_property_values::asset_model_id,
            model_property_values::namespace_id,
            model_property_values::id,
        )
    {
        type Output = <(
            model_property_values::asset_model_namespace_id,
            model_property_values::asset_model_id,
            model_property_values::namespace_id,
            model_property_values::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ModelPropertyValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.asset_model_namespace_id, key.asset_model_id, key.namespace_id, key.id),
            )
        }
    }
    /// Sets the `declaration_model_namespace_id, declaration_model_id,
    /// declaration_namespace_id, declaration_id` columns of a
    /// `model_property_values` row from one key on its builder.
    pub trait SetModelPropertyValueModelPropertyDeclarationKey: Sized {
        /// Sets `declaration_model_namespace_id`, `declaration_model_id`,
        /// `declaration_namespace_id`, `declaration_id` from `key`.
        fn model_property_declaration_key_ref(
            &mut self,
            key: ::aps_model_property_declarations::ModelPropertyDeclarationKey,
        ) -> &mut Self;
        /// Sets `declaration_model_namespace_id`, `declaration_model_id`,
        /// `declaration_namespace_id`, `declaration_id` from `key`.
        #[inline]
        #[must_use]
        fn model_property_declaration_key(
            mut self,
            key: ::aps_model_property_declarations::ModelPropertyDeclarationKey,
        ) -> Self {
            self.model_property_declaration_key_ref(key);
            self
        }
    }
    impl<T> SetModelPropertyValueModelPropertyDeclarationKey for T
    where
        T: ::diesel_builders::SetColumn<model_property_values::declaration_model_namespace_id>
            + ::diesel_builders::SetColumn<model_property_values::declaration_model_id>
            + ::diesel_builders::SetColumn<model_property_values::declaration_namespace_id>
            + ::diesel_builders::SetColumn<model_property_values::declaration_id>,
    {
        #[inline]
        fn model_property_declaration_key_ref(
            &mut self,
            key: ::aps_model_property_declarations::ModelPropertyDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                model_property_values::declaration_model_namespace_id,
            >::set_column(self, key.model_namespace_id);
            ::diesel_builders::SetColumn::<model_property_values::declaration_model_id>::set_column(
                self,
                key.model_id,
            );
            ::diesel_builders::SetColumn::<
                model_property_values::declaration_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<model_property_values::declaration_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `declaration_model_namespace_id, declaration_model_id,
    /// declaration_namespace_id, declaration_id` columns of a
    /// `model_property_values` row from one key on its builder.
    pub trait SetModelPropertyValueValueDeclarationKey: Sized {
        /// Sets `declaration_model_namespace_id`, `declaration_model_id`,
        /// `declaration_namespace_id`, `declaration_id` from `key`.
        fn value_declaration_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `declaration_model_namespace_id`, `declaration_model_id`,
        /// `declaration_namespace_id`, `declaration_id` from `key`.
        #[inline]
        #[must_use]
        fn value_declaration_key(
            mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> Self {
            self.value_declaration_key_ref(key);
            self
        }
    }
    impl<T> SetModelPropertyValueValueDeclarationKey for T
    where
        T: ::diesel_builders::SetColumn<model_property_values::declaration_model_namespace_id>
            + ::diesel_builders::SetColumn<model_property_values::declaration_model_id>
            + ::diesel_builders::SetColumn<model_property_values::declaration_namespace_id>
            + ::diesel_builders::SetColumn<model_property_values::declaration_id>,
    {
        #[inline]
        fn value_declaration_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                model_property_values::declaration_model_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<model_property_values::declaration_model_id>::set_column(
                self,
                key.owner_id,
            );
            ::diesel_builders::SetColumn::<
                model_property_values::declaration_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<model_property_values::declaration_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_values,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_values,
        ::aps_model_property_declarations::model_property_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        model_property_values,
        ::aps_value_declarations::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(model_property_values, ::aps_values::values);
}
pub use model_property_values_model::*;
pub mod procedure_template_property_variables_model {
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
    /// A variable of a template that reads or writes a property of the model or
    /// the asset another variable of that template holds.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(resource_namespace_id, resource_id, variable_namespace_id, variable_id))]
    #[table_model(
        foreign_key(
            (
                variable_namespace_id,
                variable_id,
                resource_namespace_id,
                resource_id,
                organization_namespace_id,
                organization_id,
                reading_direction_id
            ),
            (
                ::aps_value_declarations::procedure_template_variables::namespace_id,
                ::aps_value_declarations::procedure_template_variables::id,
                ::aps_value_declarations::procedure_template_variables::procedure_template_namespace_id,
                ::aps_value_declarations::procedure_template_variables::procedure_template_id,
                ::aps_value_declarations::procedure_template_variables::organization_namespace_id,
                ::aps_value_declarations::procedure_template_variables::organization_id,
                ::aps_value_declarations::procedure_template_variables::direction_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                resource_namespace_id,
                resource_id,
                variable_namespace_id,
                variable_id,
                organization_namespace_id,
                organization_id,
                value_kind_id,
                unit_text
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id,
                ::aps_value_declarations::value_declarations::value_kind_id,
                ::aps_value_declarations::value_declarations::unit_text
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                resource_namespace_id,
                resource_id,
                root_kind,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::kind,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                resource_namespace_id,
                resource_id,
                asset_variable_namespace_id,
                asset_variable_id,
                organization_namespace_id,
                organization_id,
                asset_variable_kind_id
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::organization_namespace_id,
                ::aps_value_declarations::value_declarations::organization_id,
                ::aps_value_declarations::value_declarations::value_kind_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                property_model_namespace_id,
                property_model_id,
                property_namespace_id,
                property_id
            ),
            (
                ::aps_model_property_declarations::model_property_declarations::model_namespace_id,
                ::aps_model_property_declarations::model_property_declarations::model_id,
                ::aps_model_property_declarations::model_property_declarations::namespace_id,
                ::aps_model_property_declarations::model_property_declarations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                property_model_namespace_id,
                property_model_id,
                property_namespace_id,
                property_id,
                value_kind_id,
                unit_text
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::value_kind_id,
                ::aps_value_declarations::value_declarations::unit_text
            )
        )
    )]
    #[diesel(table_name = procedure_template_property_variables)]
    pub struct ProcedureTemplatePropertyVariable {
        /// Namespace of `variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable reading or writing the property.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        variable_id: ::rosetta_uuid::Uuid,
        /// Namespace of `resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Template owning both variables.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Kind of the variable and of the property.
        #[infallible]
        value_kind_id: String,
        /// Unit of the variable and of the property, empty where they name
        /// none.
        #[table_model(database_default)]
        #[infallible]
        unit_text: String,
        /// Namespace of `asset_variable_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Variable holding the model or the asset whose property is read.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_variable_id: ::rosetta_uuid::Uuid,
        /// Kind of `asset_variable_id`, copied from it.
        asset_variable_kind_id: String,
        /// Namespace of `property_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        property_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model declaring the property `property_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        property_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `property_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        property_namespace_id: ::rosetta_uuid::Uuid,
        /// Property declaration the variable reads or writes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        property_id: ::rosetta_uuid::Uuid,
        /// Whether the run writes the property of its asset.
        #[table_model(database_default)]
        #[infallible]
        writes: bool,
        /// Constant `local` where the variable reads the property.
        #[table_model(generated)]
        reading_direction_id: Option<String>,
    }
    impl
        ::diesel_builders::ValidateColumn<
            procedure_template_property_variables::asset_variable_kind_id,
        >
        for <procedure_template_property_variables::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(asset_variable_kind_id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !((asset_variable_kind_id.as_str() == "asset")
                || (asset_variable_kind_id.as_str() == "asset_model"))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::procedure_template_property_variables::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::procedure_template_property_variables::asset_variable_kind_id::NAME,
                        ],
                        "asset_variable_kind_id = ANY(ARRAY['asset'::TEXT, 'asset_model'::TEXT])",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ProcedureTemplatePropertyVariable {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplatePropertyVariableKey {
            ProcedureTemplatePropertyVariableKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                variable_namespace_id: self.variable_namespace_id,
                variable_id: self.variable_id,
            }
        }
        /// Returns the key of the `model_property_declarations` row that
        /// foreign key `procedure_template_property_variables
        /// (property_model_namespace_id, property_model_id,
        /// property_namespace_id, property_id) REFERENCES
        /// model_property_declarations (model_namespace_id, model_id,
        /// namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn property_key(
            &self,
        ) -> ::aps_model_property_declarations::ModelPropertyDeclarationKey {
            ::aps_model_property_declarations::ModelPropertyDeclarationKey {
                model_namespace_id: self.property_model_namespace_id,
                model_id: self.property_model_id,
                namespace_id: self.property_namespace_id,
                id: self.property_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_property_variables`.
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
    pub struct ProcedureTemplatePropertyVariableKey {
        /// The `resource_namespace_id` column of the key.
        pub resource_namespace_id: ::rosetta_uuid::Uuid,
        /// The `resource_id` column of the key.
        pub resource_id: ::rosetta_uuid::Uuid,
        /// The `variable_namespace_id` column of the key.
        pub variable_namespace_id: ::rosetta_uuid::Uuid,
        /// The `variable_id` column of the key.
        pub variable_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_property_variables` row
    /// from one key on its builder.
    pub trait SetProcedureTemplatePropertyVariableKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplatePropertyVariableKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplatePropertyVariableKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplatePropertyVariableKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_property_variables::table>
            + ::diesel_builders::SetColumn<
                procedure_template_property_variables::resource_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_property_variables::resource_id>
            + ::diesel_builders::SetColumn<
                procedure_template_property_variables::variable_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_property_variables::variable_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplatePropertyVariableKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::resource_namespace_id,
            >::set_column(self, key.resource_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::resource_id,
            >::set_column(self, key.resource_id);
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::variable_namespace_id,
            >::set_column(self, key.variable_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::variable_id,
            >::set_column(self, key.variable_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplatePropertyVariableKey>
        for (
            procedure_template_property_variables::resource_namespace_id,
            procedure_template_property_variables::resource_id,
            procedure_template_property_variables::variable_namespace_id,
            procedure_template_property_variables::variable_id,
        )
    {
        type Output = <(
            procedure_template_property_variables::resource_namespace_id,
            procedure_template_property_variables::resource_id,
            procedure_template_property_variables::variable_namespace_id,
            procedure_template_property_variables::variable_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplatePropertyVariableKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.resource_namespace_id,
                    key.resource_id,
                    key.variable_namespace_id,
                    key.variable_id,
                ),
            )
        }
    }
    /// Sets the `property_model_namespace_id, property_model_id,
    /// property_namespace_id, property_id` columns of a
    /// `procedure_template_property_variables` row from one key on its builder.
    pub trait SetProcedureTemplatePropertyVariablePropertyKey: Sized {
        /// Sets `property_model_namespace_id`, `property_model_id`,
        /// `property_namespace_id`, `property_id` from `key`.
        fn property_key_ref(
            &mut self,
            key: ::aps_model_property_declarations::ModelPropertyDeclarationKey,
        ) -> &mut Self;
        /// Sets `property_model_namespace_id`, `property_model_id`,
        /// `property_namespace_id`, `property_id` from `key`.
        #[inline]
        #[must_use]
        fn property_key(
            mut self,
            key: ::aps_model_property_declarations::ModelPropertyDeclarationKey,
        ) -> Self {
            self.property_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplatePropertyVariablePropertyKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_property_variables::property_model_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_property_variables::property_model_id>
            + ::diesel_builders::SetColumn<
                procedure_template_property_variables::property_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_property_variables::property_id>,
    {
        #[inline]
        fn property_key_ref(
            &mut self,
            key: ::aps_model_property_declarations::ModelPropertyDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::property_model_namespace_id,
            >::set_column(self, key.model_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::property_model_id,
            >::set_column(self, key.model_id);
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::property_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_property_variables::property_id,
            >::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_property_variables,
        ::aps_model_property_declarations::model_property_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_property_variables,
        ::aps_value_declarations::procedure_template_variables
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_property_variables,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_property_variables,
        ::aps_value_declarations::value_declarations
    );
}
pub use procedure_template_property_variables_model::*;
