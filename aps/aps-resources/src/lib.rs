#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_resources;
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
                ::aps_resources::assets::namespace_id,
                ::aps_resources::assets::id,
                ::aps_resources::assets::organization_namespace_id,
                ::aps_resources::assets::organization_id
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
    ::diesel::allow_tables_to_appear_in_same_query!(asset_lifecycle_facts, ::aps_resources::assets);
}
pub use asset_lifecycle_facts_model::*;
pub mod asset_models_model {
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
    /// Asset models describe kinds of things (a tube model, a balance model, a
    /// plant species), assets are the tracked things themselves. Both are
    /// connetto `resources` of kind `'ownable'` living in one project, whose
    /// name is unique within that project.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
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
            (drawing_namespace_id, drawing_id),
            (::aps_resources::drawings::namespace_id, ::aps_resources::drawings::id)
        )
    )]
    #[table_model(
        foreign_key(
            (drawing_namespace_id, drawing_id, drawing_archived),
            (
                ::aps_resources::drawings::namespace_id,
                ::aps_resources::drawings::id,
                ::aps_resources::drawings::archived
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_model_namespace_id,
                parent_model_id,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                asset_models::namespace_id,
                asset_models::id,
                asset_models::organization_namespace_id,
                asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_model_namespace_id,
                parent_model_id,
                parent_model_archived,
                parent_model_organization_namespace_id,
                parent_model_organization_id
            ),
            (
                asset_models::namespace_id,
                asset_models::id,
                asset_models::archived,
                asset_models::organization_namespace_id,
                asset_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = asset_models)]
    pub struct AssetModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the connetto `resource` of kind `'ownable'` this model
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
        /// connetto project holding the model.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Most concrete APS table holding this model.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Name, unique within the project.
        name: String,
        /// Free-text description.
        description: Option<String>,
        /// Namespace of `drawing_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        drawing_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Drawing showing the model, absent when the nearest ancestor setting
        /// one shows it.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        drawing_id: Option<::rosetta_uuid::Uuid>,
        /// `part-NAME` group of the drawing showing the model alone, absent
        /// when the nearest ancestor setting one names it or the whole drawing
        /// shows the model.
        drawing_part: Option<String>,
        /// Namespace of `parent_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// More general model this one specialises. Immutable, so the rows of
        /// `asset_model_ancestors` never go stale.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `parent_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto organization owning the row named by `parent_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_id: Option<::rosetta_uuid::Uuid>,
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
        /// Archive state of the row named by `parent_model_id`.
        #[table_model(database_default)]
        #[infallible]
        parent_model_archived: bool,
        /// Archive state of the row named by `drawing_id`.
        #[table_model(database_default)]
        #[infallible]
        drawing_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        asset_models::project_namespace_id,
        asset_models::project_id,
        asset_models::name,
        asset_models::organization_namespace_id,
        asset_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_models::namespace_id,
        asset_models::id,
        asset_models::project_namespace_id,
        asset_models::project_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_models::namespace_id,
        asset_models::id,
        asset_models::project_namespace_id,
        asset_models::project_id,
        asset_models::organization_namespace_id,
        asset_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_models::namespace_id,
        asset_models::id,
        asset_models::organization_namespace_id,
        asset_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_models::namespace_id,
        asset_models::id,
        asset_models::parent_model_namespace_id,
        asset_models::parent_model_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_models::namespace_id,
        asset_models::id,
        asset_models::parent_model_namespace_id,
        asset_models::parent_model_id,
        asset_models::parent_model_organization_namespace_id,
        asset_models::parent_model_organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_models::namespace_id,
        asset_models::id,
        asset_models::parent_model_namespace_id,
        asset_models::parent_model_id,
        asset_models::organization_namespace_id,
        asset_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_models::namespace_id,
        asset_models::id,
        asset_models::archived,
        asset_models::organization_namespace_id,
        asset_models::organization_id
    );
    impl ::diesel_builders::ValidateColumn<asset_models::name>
        for <asset_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_models::name::NAME,
                ));
            }
            if name.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_models::name::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<asset_models::description>
        for <asset_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_models::description::NAME,
                ));
            }
            if description.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_models::description::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<asset_models::drawing_part>
        for <asset_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(drawing_part: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if !({
                static PATTERN: ::std::sync::LazyLock<::regex::Regex> = ::std::sync::LazyLock::new(
                    || {
                        ::regex::Regex::new(
                            "(?:\\A[\0-\u{8}\u{e}-\u{1f}!-\u{84}\u{86}-\u{9f}¡-ᙿᚁ-\u{1fff}\u{200b}-‧\u{202a}-\u{202e}‰-⁞\u{2060}-⿿、-\u{10ffff}]+\\z)",
                        )
                        .expect("synql compiled the pattern when generating this crate")
                    },
                );
                PATTERN.is_match(drawing_part.as_str())
            }) {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::asset_models::drawing_part::NAME],
                    "drawing_part ~ '^[^[:space:]]+$'::TEXT",
                ));
            }
            if drawing_part.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::asset_models::drawing_part::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<asset_models::kind>
        for <asset_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::asset_models::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<asset_models::table>
        for <asset_models::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(drawing_namespace_id), Some(drawing_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    asset_models::drawing_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::drawing_id,
                >>::may_get_column_ref(self),
            ) && (*drawing_namespace_id).is_none() != (*drawing_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_models::drawing_namespace_id::NAME,
                            crate::asset_models::drawing_id::NAME,
                        ],
                        "(drawing_namespace_id IS NULL) = (drawing_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(parent_model_id),
                Some(parent_model_organization_namespace_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_organization_namespace_id,
                >>::may_get_column_ref(self),
            )
                && (*parent_model_organization_namespace_id).is_none()
                    != (*parent_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_models::parent_model_organization_namespace_id::NAME,
                            crate::asset_models::parent_model_id::NAME,
                        ],
                        "(parent_model_organization_namespace_id IS NULL) = (parent_model_id IS NULL)",
                    ),
                );
            }
            if let (Some(parent_model_id), Some(parent_model_organization_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_organization_id,
                >>::may_get_column_ref(self),
            )
                && (*parent_model_organization_id).is_none()
                    != (*parent_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_models::parent_model_organization_id::NAME,
                            crate::asset_models::parent_model_id::NAME,
                        ],
                        "(parent_model_organization_id IS NULL) = (parent_model_id IS NULL)",
                    ),
                );
            }
            if let (Some(parent_model_namespace_id), Some(parent_model_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_id,
                >>::may_get_column_ref(self),
            ) && (*parent_model_namespace_id).is_none() != (*parent_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_models::parent_model_namespace_id::NAME,
                            crate::asset_models::parent_model_id::NAME,
                        ],
                        "(parent_model_namespace_id IS NULL) = (parent_model_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(parent_model_namespace_id),
                Some(parent_model_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    asset_models::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*parent_model_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*parent_model_id).zip(Some(*id)).map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::asset_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::asset_models::parent_model_namespace_id::NAME,
                            crate::asset_models::namespace_id::NAME,
                            crate::asset_models::parent_model_id::NAME,
                            crate::asset_models::id::NAME,
                        ],
                        "(parent_model_namespace_id <> namespace_id) OR (parent_model_id <> id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for AssetModel {
        fn get_column_ref(
            &self,
        ) -> &<asset_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for AssetModel {
        fn get_column_ref(
            &self,
        ) -> &<asset_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl AssetModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetModelKey {
            AssetModelKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `drawings` row that foreign key `asset_models
        /// (drawing_namespace_id, drawing_id) REFERENCES drawings
        /// (namespace_id, id)` references, or `None` while one of its columns
        /// is null.
        #[inline]
        #[must_use]
        pub fn drawing_key(&self) -> Option<::aps_resources::DrawingKey> {
            Some(::aps_resources::DrawingKey {
                namespace_id: self.drawing_namespace_id?,
                id: self.drawing_id?,
            })
        }
    }
    /// The primary key of a row of `asset_models`.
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
    pub struct AssetModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_models` row from one key on its
    /// builder.
    pub trait SetAssetModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_models::table>
            + ::diesel_builders::SetColumn<asset_models::namespace_id>
            + ::diesel_builders::SetColumn<asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_models::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `asset_models` row from one key on
    /// its builder.
    pub trait TrySetAssetModelKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: AssetModelKey,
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
            key: AssetModelKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_models::table>
            + ::diesel_builders::TrySetColumn<asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<asset_models::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_models::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_models::id>>::Error>,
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
            key: AssetModelKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_models::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_models::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<AssetModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: AssetModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetModelKey>
        for (asset_models::namespace_id, asset_models::id)
    {
        type Output = <(
            asset_models::namespace_id,
            asset_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AssetModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `drawing_namespace_id, drawing_id` columns of a `asset_models`
    /// row from one key on its builder.
    pub trait SetAssetModelDrawingKey: Sized {
        /// Sets `drawing_namespace_id`, `drawing_id` from `key`.
        fn drawing_key_ref(&mut self, key: ::aps_resources::DrawingKey) -> &mut Self;
        /// Sets `drawing_namespace_id`, `drawing_id` from `key`.
        #[inline]
        #[must_use]
        fn drawing_key(mut self, key: ::aps_resources::DrawingKey) -> Self {
            self.drawing_key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelDrawingKey for T
    where
        T: ::diesel_builders::SetColumn<asset_models::drawing_namespace_id>
            + ::diesel_builders::SetColumn<asset_models::drawing_id>,
    {
        #[inline]
        fn drawing_key_ref(&mut self, key: ::aps_resources::DrawingKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_models::drawing_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_models::drawing_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `drawing_namespace_id, drawing_id` columns of a
    /// `asset_models` row from one key on its builder.
    pub trait TrySetAssetModelDrawingKey: Sized {
        /// Checks and sets `drawing_namespace_id`, `drawing_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_drawing_key_ref(
            &mut self,
            key: ::aps_resources::DrawingKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `drawing_namespace_id`, `drawing_id` from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_drawing_key(
            mut self,
            key: ::aps_resources::DrawingKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_drawing_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetAssetModelDrawingKey for T
    where
        T: ::diesel_builders::TrySetColumn<asset_models::drawing_namespace_id>
            + ::diesel_builders::TrySetColumn<asset_models::drawing_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<asset_models::drawing_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<asset_models::drawing_id>>::Error>,
    {
        #[inline]
        fn try_drawing_key_ref(
            &mut self,
            key: ::aps_resources::DrawingKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<asset_models::drawing_namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<asset_models::drawing_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(asset_models, ::aps_resources::drawings);
    ::diesel::allow_tables_to_appear_in_same_query!(asset_models, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(asset_models, ::aps_resources::table_names);
}
pub use asset_models_model::*;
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
pub mod brands_model {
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
    /// Project-scoped brand catalog.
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
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = brands)]
    pub struct Brand {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Resource identity.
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
        /// Project containing this ownable.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Concrete APS table holding this row.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Brand display name.
        name: String,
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
    }
    ::diesel_builders::prelude::unique_index!(
        brands::namespace_id,
        brands::id,
        brands::organization_namespace_id,
        brands::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        brands::project_namespace_id,
        brands::project_id,
        brands::name,
        brands::organization_namespace_id,
        brands::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        brands::namespace_id,
        brands::id,
        brands::archived,
        brands::organization_namespace_id,
        brands::organization_id
    );
    impl ::diesel_builders::ValidateColumn<brands::table_name_id>
        for <brands::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            table_name_id: &::aps_public_table_kind::TableKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *table_name_id != ::aps_public_table_kind::TableKind::Brands {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::brands::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::brands::table_name_id::NAME],
                    "table_name_id = 'brands'::table_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<brands::name>
        for <brands::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::brands::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::brands::name::NAME,
                ));
            }
            if name.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::brands::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::brands::name::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<brands::kind>
        for <brands::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::brands::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::brands::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Brand {
        fn get_column_ref(
            &self,
        ) -> &<brands::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Brand {
        fn get_column_ref(&self) -> &<brands::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Brand {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> BrandKey {
            BrandKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `brands`.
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
    pub struct BrandKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `brands` row from one key on its builder.
    pub trait SetBrandKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: BrandKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: BrandKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetBrandKey for T
    where
        T: ::diesel::associations::HasTable<Table = brands::table>
            + ::diesel_builders::SetColumn<brands::namespace_id>
            + ::diesel_builders::SetColumn<brands::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: BrandKey) -> &mut Self {
            ::diesel_builders::SetColumn::<brands::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<brands::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `brands` row from one key on its
    /// builder.
    pub trait TrySetBrandKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: BrandKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(mut self, key: BrandKey) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetBrandKey for T
    where
        T: ::diesel::associations::HasTable<Table = brands::table>
            + ::diesel_builders::TrySetColumn<brands::namespace_id>
            + ::diesel_builders::TrySetColumn<brands::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<brands::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<brands::id>>::Error>,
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
            key: BrandKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<brands::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<brands::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<BrandKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: BrandKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<BrandKey> for (brands::namespace_id, brands::id) {
        type Output = <(brands::namespace_id, brands::id) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: BrandKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(brands, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(brands, ::aps_resources::table_names);
}
pub use brands_model::*;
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
                    label: Some("Namespace of `organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "organization_id",
                    label: Some("connetto organization owning the row."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "digital_asset_model_namespace_id",
                    label: Some("Namespace of `digital_asset_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "digital_asset_model_id",
                    label: Some("Model of the asset, which must be a digital asset model."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "digital_asset_model_organization_namespace_id",
                    label: Some("Namespace of `digital_asset_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "digital_asset_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `digital_asset_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "file_id",
                    label: Some(
                        "Content identity of the file the asset is, attached to the asset before the asset names it.",
                    ),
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
    #[table_model(ancestors(aps_resources::resources, aps_resources::assets))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::assets::namespace_id, ::aps_resources::assets::id)
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id, file_id),
            (
                ::aps_resources::connetto_file_attachments::resource_namespace_id,
                ::aps_resources::connetto_file_attachments::resource_id,
                ::aps_resources::connetto_file_attachments::file_id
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
        #[same_as(aps_resources::assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row.
        #[same_as(aps_resources::assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `digital_asset_model_id`.
        #[same_as(aps_resources::assets::model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        digital_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the asset, which must be a digital asset model.
        #[same_as(aps_resources::assets::model_id)]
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
        #[same_as(aps_resources::assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Content identity of the file the asset is, attached to the asset
        /// before the asset names it.
        #[infallible]
        file_id: Vec<u8>,
    }
    impl ::diesel_builders::GetColumn<aps_resources::assets::namespace_id> for DigitalAsset {
        fn get_column_ref(
            &self,
        ) -> &<digital_assets::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::assets::id> for DigitalAsset {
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
        pub fn connetto_file_attachment_key(&self) -> ::aps_resources::ConnettoFileAttachmentKey {
            ::aps_resources::ConnettoFileAttachmentKey {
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
            + ::diesel_builders::SetColumn<::aps_resources::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::assets::id>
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
            ::diesel_builders::SetColumn::<::aps_resources::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::assets::id>::set_column(self, key.id);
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
            + ::diesel_builders::TrySetColumn<::aps_resources::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<digital_assets::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<digital_assets::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::assets::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::assets::id>>::Error>,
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
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::assets::id>::try_set_column(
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
    impl From<DigitalAssetKey> for ::aps_resources::AssetKey {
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
            key: ::aps_resources::ConnettoFileAttachmentKey,
        ) -> &mut Self;
        /// Sets `namespace_id`, `id`, `file_id` from `key`.
        #[inline]
        #[must_use]
        fn connetto_file_attachment_key(
            mut self,
            key: ::aps_resources::ConnettoFileAttachmentKey,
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
            key: ::aps_resources::ConnettoFileAttachmentKey,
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
            key: ::aps_resources::ConnettoFileAttachmentKey,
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
            key: ::aps_resources::ConnettoFileAttachmentKey,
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
            key: ::aps_resources::ConnettoFileAttachmentKey,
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
    ::diesel::allow_tables_to_appear_in_same_query!(digital_assets, ::aps_resources::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        digital_assets,
        ::aps_resources::connetto_file_attachments
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        digital_assets,
        ::aps_resources::digital_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(digital_assets, ::aps_resources::resources);
}
pub use digital_assets_model::*;
pub mod drawings_model {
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
    /// Drawings showing asset models in procedure animations, each one `svgoat`
    /// asset whose `part-NAME` groups models may show alone. A drawing is a
    /// connetto `resource` of kind `'ownable'` living in one project, whose
    /// name is unique within that project.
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
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = drawings)]
    pub struct Drawing {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Resource identity.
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
        /// Project containing this ownable.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Concrete APS table holding this row.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Name, unique within the project.
        name: String,
        /// Free-text description.
        description: Option<String>,
        /// SVG text of the `svgoat` asset, at most 1 MiB.
        svg: String,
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
    }
    ::diesel_builders::prelude::unique_index!(
        drawings::project_namespace_id,
        drawings::project_id,
        drawings::name,
        drawings::organization_namespace_id,
        drawings::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        drawings::namespace_id,
        drawings::id,
        drawings::archived
    );
    impl ::diesel_builders::ValidateColumn<drawings::table_name_id>
        for <drawings::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            table_name_id: &::aps_public_table_kind::TableKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *table_name_id != ::aps_public_table_kind::TableKind::Drawings {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::drawings::table_name_id::NAME],
                    "table_name_id = 'drawings'::table_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<drawings::name>
        for <drawings::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::drawings::name::NAME,
                ));
            }
            if name.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::drawings::name::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<drawings::description>
        for <drawings::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::drawings::description::NAME,
                ));
            }
            if description.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::drawings::description::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<drawings::svg>
        for <drawings::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(svg: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if svg.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::drawings::svg::NAME,
                ));
            }
            if svg.as_str().len() > 1048576usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::drawings::svg::NAME],
                    "octet_length(svg) <= 1048576",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<drawings::kind>
        for <drawings::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::drawings::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Drawing {
        fn get_column_ref(
            &self,
        ) -> &<drawings::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Drawing {
        fn get_column_ref(&self) -> &<drawings::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Drawing {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DrawingKey {
            DrawingKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `drawings`.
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
    pub struct DrawingKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `drawings` row from one key on its builder.
    pub trait SetDrawingKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DrawingKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DrawingKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDrawingKey for T
    where
        T: ::diesel::associations::HasTable<Table = drawings::table>
            + ::diesel_builders::SetColumn<drawings::namespace_id>
            + ::diesel_builders::SetColumn<drawings::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DrawingKey) -> &mut Self {
            ::diesel_builders::SetColumn::<drawings::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<drawings::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `drawings` row from one key on its
    /// builder.
    pub trait TrySetDrawingKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: DrawingKey,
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
            key: DrawingKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetDrawingKey for T
    where
        T: ::diesel::associations::HasTable<Table = drawings::table>
            + ::diesel_builders::TrySetColumn<drawings::namespace_id>
            + ::diesel_builders::TrySetColumn<drawings::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<drawings::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<drawings::id>>::Error>,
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
            key: DrawingKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<drawings::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<drawings::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<DrawingKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: DrawingKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<DrawingKey> for (drawings::namespace_id, drawings::id) {
        type Output =
            <(drawings::namespace_id, drawings::id) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: DrawingKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(drawings, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(drawings, ::aps_resources::table_names);
}
pub use drawings_model::*;
pub mod grants_model {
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
    /// Resource roles assigned to non-user grantees.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(resource_namespace_id, resource_id, grantee_namespace_id, grantee_id))]
    #[table_model(
        foreign_key(
            (resource_namespace_id, resource_id, resource_archived),
            (
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::archived
            )
        )
    )]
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
    #[table_model(
        foreign_key(
            (grantee_namespace_id, grantee_id, grantee_kind),
            (
                ::aps_organizations::grantees::namespace_id,
                ::aps_organizations::grantees::id,
                ::aps_organizations::grantees::kind
            )
        )
    )]
    #[diesel(table_name = grants)]
    pub struct Grant {
        /// Namespace of the resource covered by the grant.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the resource covered by the grant.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Kind of the resource covered by the grant.
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        resource_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of the organization containing the granted resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization containing the granted resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of the principal receiving the grant.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        grantee_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the principal receiving the grant.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        grantee_id: ::rosetta_uuid::Uuid,
        /// Grantee category used to restrict audience and link privileges.
        #[infallible]
        #[diesel(sql_type = ::aps_authz_grantee_kind::sql_types::GranteeKind)]
        grantee_kind: ::aps_authz_grantee_kind::GranteeKind,
        /// Granted access level, one of `reader`, `writer` or `admin`.
        #[infallible]
        #[diesel(sql_type = ::aps_authz_role::sql_types::Role)]
        role: ::aps_authz_role::Role,
        /// Grant expiration time, absent for an indefinite grant.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: Option<::rosetta_utc::TimestampUTC>,
        /// Resource archive state maintained through cascading updates.
        #[table_model(generated)]
        resource_archived: bool,
    }
    impl ::diesel_builders::ValidateRecord<grants::table>
        for <grants::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(grantee_kind), Some(role)) = (
                <Self as diesel_builders::MayGetColumn<grants::grantee_kind>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<grants::role>>::may_get_column_ref(self),
            ) && !((((*grantee_kind != ::aps_authz_grantee_kind::GranteeKind::Everyone)
                && (*grantee_kind != ::aps_authz_grantee_kind::GranteeKind::SignedIn))
                && (*grantee_kind != ::aps_authz_grantee_kind::GranteeKind::Link))
                || (*role < ::aps_authz_role::Role::Admin))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::grants::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::grants::grantee_kind::NAME, crate::grants::role::NAME],
                    "(grantee_kind <> ALL(ARRAY['everyone'::authz.grantee_kind, 'signed_in'::authz.grantee_kind, 'link'::authz.grantee_kind])) OR (role < 'admin'::authz.role)",
                ));
            }
            Ok(())
        }
    }
    impl Grant {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> GrantKey {
            GrantKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                grantee_namespace_id: self.grantee_namespace_id,
                grantee_id: self.grantee_id,
            }
        }
    }
    /// The primary key of a row of `grants`.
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
    pub struct GrantKey {
        /// The `resource_namespace_id` column of the key.
        pub resource_namespace_id: ::rosetta_uuid::Uuid,
        /// The `resource_id` column of the key.
        pub resource_id: ::rosetta_uuid::Uuid,
        /// The `grantee_namespace_id` column of the key.
        pub grantee_namespace_id: ::rosetta_uuid::Uuid,
        /// The `grantee_id` column of the key.
        pub grantee_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `grants` row from one key on its builder.
    pub trait SetGrantKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: GrantKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: GrantKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetGrantKey for T
    where
        T: ::diesel::associations::HasTable<Table = grants::table>
            + ::diesel_builders::SetColumn<grants::resource_namespace_id>
            + ::diesel_builders::SetColumn<grants::resource_id>
            + ::diesel_builders::SetColumn<grants::grantee_namespace_id>
            + ::diesel_builders::SetColumn<grants::grantee_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: GrantKey) -> &mut Self {
            ::diesel_builders::SetColumn::<grants::resource_namespace_id>::set_column(
                self,
                key.resource_namespace_id,
            );
            ::diesel_builders::SetColumn::<grants::resource_id>::set_column(self, key.resource_id);
            ::diesel_builders::SetColumn::<grants::grantee_namespace_id>::set_column(
                self,
                key.grantee_namespace_id,
            );
            ::diesel_builders::SetColumn::<grants::grantee_id>::set_column(self, key.grantee_id);
            self
        }
    }
    /// Checks and sets the primary key of a `grants` row from one key on its
    /// builder.
    pub trait TrySetGrantKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: GrantKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(mut self, key: GrantKey) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetGrantKey for T
    where
        T: ::diesel::associations::HasTable<Table = grants::table>
            + ::diesel_builders::TrySetColumn<grants::resource_namespace_id>
            + ::diesel_builders::TrySetColumn<grants::resource_id>
            + ::diesel_builders::TrySetColumn<grants::grantee_namespace_id>
            + ::diesel_builders::TrySetColumn<grants::grantee_id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<grants::resource_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<grants::resource_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<grants::grantee_namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<grants::grantee_id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: GrantKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<grants::resource_namespace_id>::try_set_column(
                self,
                key.resource_namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<grants::resource_id>::try_set_column(
                self,
                key.resource_id,
            )?;
            ::diesel_builders::TrySetColumn::<grants::grantee_namespace_id>::try_set_column(
                self,
                key.grantee_namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<grants::grantee_id>::try_set_column(
                self,
                key.grantee_id,
            )?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<GrantKey>
        for (
            grants::resource_namespace_id,
            grants::resource_id,
            grants::grantee_namespace_id,
            grants::grantee_id,
        )
    {
        type Output = <(
            grants::resource_namespace_id,
            grants::resource_id,
            grants::grantee_namespace_id,
            grants::grantee_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: GrantKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.resource_namespace_id,
                    key.resource_id,
                    key.grantee_namespace_id,
                    key.grantee_id,
                ),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(grants, ::aps_organizations::grantees);
    ::diesel::allow_tables_to_appear_in_same_query!(grants, ::aps_resources::resources);
}
pub use grants_model::*;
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
        aps_resources::digital_asset_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::digital_asset_models::namespace_id,
                ::aps_resources::digital_asset_models::id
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
        #[same_as(aps_resources::digital_asset_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::digital_asset_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Image media type pinned to the digital model.
        #[same_as(aps_resources::digital_asset_models::mime_type)]
        mime_type: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::digital_asset_models::archived)]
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
                    "mime_type ~~ 'image/%'::TEXT",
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
    impl ::diesel_builders::GetColumn<aps_resources::digital_asset_models::namespace_id>
        for PhotographModel
    {
        fn get_column_ref(
            &self,
        ) -> &<photograph_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::digital_asset_models::id> for PhotographModel {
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
            + ::diesel_builders::SetColumn<::aps_resources::digital_asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::digital_asset_models::id>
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
                ::aps_resources::digital_asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::digital_asset_models::id>::set_column(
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
            + ::diesel_builders::TrySetColumn<::aps_resources::digital_asset_models::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::digital_asset_models::id>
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
                ::aps_resources::digital_asset_models::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::digital_asset_models::id,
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
                ::aps_resources::digital_asset_models::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::digital_asset_models::id,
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
    impl From<PhotographModelKey> for ::aps_resources::DigitalAssetModelKey {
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
                    name: "photograph_model_namespace_id",
                    label: Some("Namespace of `photograph_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "photograph_model_id",
                    label: Some("Image model instantiated by this photograph."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "photograph_model_organization_namespace_id",
                    label: Some("Namespace of `photograph_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "photograph_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `photograph_model_id`.",
                    ),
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
        ::aps_resources::digital_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(photograph_models, ::aps_resources::resources);
}
pub use photograph_models_model::*;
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
        aps_resources::assets,
        aps_resources::digital_assets
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_resources::digital_assets::namespace_id,
                ::aps_resources::digital_assets::id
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
        #[same_as(aps_resources::digital_assets::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::digital_assets::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `photograph_model_id`.
        #[same_as(aps_resources::digital_assets::digital_asset_model_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        photograph_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Image model instantiated by this photograph.
        #[same_as(aps_resources::digital_assets::digital_asset_model_id)]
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
        #[same_as(aps_resources::digital_assets::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `photograph_model_id`.
        #[table_model(database_default)]
        #[infallible]
        photograph_model_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_resources::assets::namespace_id> for Photograph {
        fn get_column_ref(
            &self,
        ) -> &<photographs::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::assets::id> for Photograph {
        fn get_column_ref(
            &self,
        ) -> &<photographs::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::digital_assets::namespace_id> for Photograph {
        fn get_column_ref(
            &self,
        ) -> &<photographs::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::digital_assets::id> for Photograph {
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
            + ::diesel_builders::SetColumn<::aps_resources::assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::assets::id>
            + ::diesel_builders::SetColumn<::aps_resources::digital_assets::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::digital_assets::id>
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
            ::diesel_builders::SetColumn::<::aps_resources::assets::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_resources::assets::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_resources::digital_assets::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_resources::digital_assets::id>::set_column(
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
            + ::diesel_builders::TrySetColumn<::aps_resources::assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::digital_assets::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::digital_assets::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<photographs::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<photographs::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::assets::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::assets::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_resources::digital_assets::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<::aps_resources::digital_assets::id>>::Error,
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
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::assets::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::digital_assets::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::digital_assets::id>::try_set_column(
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
    impl From<PhotographKey> for ::aps_resources::AssetKey {
        #[inline]
        fn from(key: PhotographKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PhotographKey> for ::aps_resources::DigitalAssetKey {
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
    ::diesel::allow_tables_to_appear_in_same_query!(photographs, ::aps_resources::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(photographs, ::aps_resources::digital_assets);
    ::diesel::allow_tables_to_appear_in_same_query!(
        photographs,
        ::aps_resources::photograph_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(photographs, ::aps_resources::resources);
}
pub use photographs_model::*;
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
                ::aps_resources::savepoints::namespace_id,
                ::aps_resources::savepoints::id,
                ::aps_resources::savepoints::fork_namespace_id,
                ::aps_resources::savepoints::fork_id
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
    /// Checks and sets the primary key of a `proposals` row from one key on its
    /// builder.
    pub trait TrySetProposalKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ProposalKey,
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
            key: ProposalKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetProposalKey for T
    where
        T: ::diesel::associations::HasTable<Table = proposals::table>
            + ::diesel_builders::TrySetColumn<proposals::namespace_id>
            + ::diesel_builders::TrySetColumn<proposals::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<proposals::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<proposals::id>>::Error>,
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
            key: ProposalKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<proposals::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<proposals::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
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
    ::diesel::allow_tables_to_appear_in_same_query!(proposals, ::aps_resources::savepoints);
}
pub use proposals_model::*;
pub mod resources_model {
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
    /// Hierarchical authorization resources with organization scope and
    /// inherited archive state.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id),
            (
                ::aps_organizations::organizations::namespace_id,
                ::aps_organizations::organizations::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                parent_namespace_id,
                parent_id,
                parent_kind
            ),
            (
                resources::organization_namespace_id,
                resources::organization_id,
                resources::namespace_id,
                resources::id,
                resources::kind
            )
        )
    )]
    #[table_model(
        foreign_key(
            (parent_namespace_id, parent_id, parent_archived),
            (resources::namespace_id, resources::id, resources::archived)
        )
    )]
    #[diesel(table_name = resources)]
    pub struct Resource {
        /// Namespace containing the resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Resource identifier within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Resource category, a live kind or a copy kind of an ownable.
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of the organization containing the resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization containing the resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of the parent resource, absent for organizations.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Identifier of the parent resource within the same organization.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_id: Option<::rosetta_uuid::Uuid>,
        /// Parent category used to constrain the resource hierarchy.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        parent_kind: Option<::aps_authz_resource_kind::ResourceKind>,
        /// Identity of the user who created an ownable or a fork, absent when
        /// an installation created it alone.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        created_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of the installation that created an ownable or a fork,
        /// alone or acting for the user.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        created_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Identifier of the installation that created an ownable or a fork,
        /// alone or acting for the user.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        created_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// Time of direct archival, absent when the resource is not directly
        /// archived.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        archived_at: Option<::rosetta_utc::TimestampUTC>,
        /// Parent archive state maintained through cascading updates.
        #[table_model(generated)]
        parent_archived: bool,
        /// Whether archival is inherited, constrained to match the parent
        /// archive state.
        #[table_model(generated)]
        inherits_archive: bool,
        /// Generated effective archive state combining direct and inherited
        /// archival.
        #[table_model(generated)]
        archived: bool,
        /// Whether writers may share this resource.
        #[table_model(database_default)]
        #[infallible]
        writers_can_share: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        resources::namespace_id,
        resources::id,
        resources::kind
    );
    ::diesel_builders::prelude::unique_index!(
        resources::organization_namespace_id,
        resources::organization_id,
        resources::namespace_id,
        resources::id
    );
    ::diesel_builders::prelude::unique_index!(
        resources::organization_namespace_id,
        resources::organization_id,
        resources::namespace_id,
        resources::id,
        resources::kind
    );
    ::diesel_builders::prelude::unique_index!(
        resources::namespace_id,
        resources::id,
        resources::archived
    );
    ::diesel_builders::prelude::unique_index!(
        resources::organization_namespace_id,
        resources::organization_id,
        resources::namespace_id,
        resources::id,
        resources::archived
    );
    ::diesel_builders::prelude::unique_index!(
        resources::organization_namespace_id,
        resources::organization_id,
        resources::namespace_id,
        resources::id,
        resources::kind,
        resources::archived
    );
    ::diesel_builders::prelude::unique_index!(
        resources::namespace_id,
        resources::id,
        resources::parent_namespace_id,
        resources::parent_id
    );
    impl ::diesel_builders::ValidateRecord<resources::table>
        for <resources::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(parent_namespace_id), Some(parent_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    resources::parent_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::parent_id,
                >>::may_get_column_ref(self),
            ) && (*parent_namespace_id).is_none() != (*parent_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::resources::parent_namespace_id::NAME,
                            crate::resources::parent_id::NAME,
                        ],
                        "(parent_namespace_id IS NULL) = (parent_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(parent_namespace_id),
                Some(parent_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    resources::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::parent_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::parent_id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*parent_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*parent_id).zip(Some(*id)).map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::resources::parent_namespace_id::NAME,
                            crate::resources::namespace_id::NAME,
                            crate::resources::parent_id::NAME,
                            crate::resources::id::NAME,
                        ],
                        "(parent_namespace_id <> namespace_id) OR (parent_id <> id)",
                    ),
                );
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(kind),
                Some(organization_namespace_id),
                Some(organization_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    resources::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::kind,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::organization_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::organization_id,
                >>::may_get_column_ref(self),
            )
                && (*kind == ::aps_authz_resource_kind::ResourceKind::Organization)
                    != ((*namespace_id == *organization_namespace_id)
                        && (*id == *organization_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::resources::kind::NAME,
                            crate::resources::namespace_id::NAME,
                            crate::resources::organization_namespace_id::NAME,
                            crate::resources::id::NAME,
                            crate::resources::organization_id::NAME,
                        ],
                        "(kind = 'organization'::authz.resource_kind) = ((namespace_id = organization_namespace_id) AND (id = organization_id))",
                    ),
                );
            }
            if let (Some(kind), Some(parent_id)) = (
                <Self as diesel_builders::MayGetColumn<resources::kind>>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<resources::parent_id>>::may_get_column_ref(
                    self,
                ),
            ) && (*kind == ::aps_authz_resource_kind::ResourceKind::Organization)
                != (*parent_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::resources::kind::NAME, crate::resources::parent_id::NAME],
                    "(kind = 'organization'::authz.resource_kind) = (parent_id IS NULL)",
                ));
            }
            if let (Some(created_by_installation_namespace_id), Some(created_by_installation_id)) =
                (
                    <Self as diesel_builders::MayGetColumn<
                        resources::created_by_installation_namespace_id,
                    >>::may_get_column_ref(self),
                    <Self as diesel_builders::MayGetColumn<
                        resources::created_by_installation_id,
                    >>::may_get_column_ref(self),
                )
                && (*created_by_installation_namespace_id).is_none()
                    != (*created_by_installation_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::resources::created_by_installation_namespace_id::NAME,
                        crate::resources::created_by_installation_id::NAME,
                    ],
                    "(created_by_installation_namespace_id IS NULL) = (created_by_installation_id IS NULL)",
                ));
            }
            if let (Some(kind), Some(created_by_id), Some(created_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    resources::kind,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::created_by_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    resources::created_by_installation_id,
                >>::may_get_column_ref(self),
            )
                && ((*kind == ::aps_authz_resource_kind::ResourceKind::Ownable)
                    || (*kind == ::aps_authz_resource_kind::ResourceKind::Fork))
                    != ((*created_by_id).is_some()
                        || (*created_by_installation_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::resources::kind::NAME,
                            crate::resources::created_by_id::NAME,
                            crate::resources::created_by_installation_id::NAME,
                        ],
                        "(kind = ANY(ARRAY['ownable'::authz.resource_kind, 'fork'::authz.resource_kind])) = ((created_by_id IS NOT NULL) OR (created_by_installation_id IS NOT NULL))",
                    ),
                );
            }
            Ok(())
        }
    }
    impl Resource {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ResourceKey {
            ResourceKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `organizations` row that foreign key
        /// `resources (organization_namespace_id, organization_id) REFERENCES
        /// organizations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
            ::aps_organizations::OrganizationKey {
                namespace_id: self.organization_namespace_id,
                id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `resources`.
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
    pub struct ResourceKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `resources` row from one key on its builder.
    pub trait SetResourceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ResourceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ResourceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetResourceKey for T
    where
        T: ::diesel::associations::HasTable<Table = resources::table>
            + ::diesel_builders::SetColumn<resources::namespace_id>
            + ::diesel_builders::SetColumn<resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ResourceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<resources::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<resources::id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the primary key of a `resources` row from one key on its
    /// builder.
    pub trait TrySetResourceKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ResourceKey,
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
            key: ResourceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetResourceKey for T
    where
        T: ::diesel::associations::HasTable<Table = resources::table>
            + ::diesel_builders::TrySetColumn<resources::namespace_id>
            + ::diesel_builders::TrySetColumn<resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<resources::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ResourceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<resources::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<resources::id>::try_set_column(self, key.id)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ResourceKey> for (resources::namespace_id, resources::id) {
        type Output =
            <(resources::namespace_id, resources::id) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: ResourceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `resources` row from one key on its builder.
    pub trait SetResourceOrganizationKey: Sized {
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self;
        /// Sets `organization_namespace_id`, `organization_id` from `key`.
        #[inline]
        #[must_use]
        fn organization_key(mut self, key: ::aps_organizations::OrganizationKey) -> Self {
            self.organization_key_ref(key);
            self
        }
    }
    impl<T> SetResourceOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<resources::organization_namespace_id>
            + ::diesel_builders::SetColumn<resources::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<resources::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<resources::organization_id>::set_column(self, key.id);
            self
        }
    }
    /// Checks and sets the `organization_namespace_id, organization_id` columns
    /// of a `resources` row from one key on its builder.
    pub trait TrySetResourceOrganizationKey: Sized {
        /// Checks and sets `organization_namespace_id`, `organization_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets `organization_namespace_id`, `organization_id` from
        /// `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_organization_key(
            mut self,
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_organization_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetResourceOrganizationKey for T
    where
        T: ::diesel_builders::TrySetColumn<resources::organization_namespace_id>
            + ::diesel_builders::TrySetColumn<resources::organization_id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<resources::organization_namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<resources::organization_id>>::Error>,
    {
        #[inline]
        fn try_organization_key_ref(
            &mut self,
            key: ::aps_organizations::OrganizationKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                resources::organization_namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<resources::organization_id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(resources, ::aps_organizations::organizations);
}
pub use resources_model::*;
pub mod revisions_model {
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
    /// Order of the published copies of a live root, the highest numbered being
    /// the newest.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Revision
    ))]
    #[diesel(table_name = revisions)]
    pub struct Revision {
        /// Namespace of the revision resource.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the revision resource within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Resource category of the revision, always `revision`.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of the live root the revision was published from.
        #[same_as(aps_resources::resources::parent_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        root_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the live root the revision was published from.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        root_id: ::rosetta_uuid::Uuid,
        /// Position of the revision among its live root's revisions, starting
        /// at one.
        number: i64,
    }
    ::diesel_builders::prelude::unique_index!(
        revisions::root_namespace_id,
        revisions::root_id,
        revisions::number
    );
    impl ::diesel_builders::ValidateColumn<revisions::number>
        for <revisions::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(number: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if number <= &0i64 {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::revisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::revisions::number::NAME,
                    0f64,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Revision {
        fn get_column_ref(
            &self,
        ) -> &<revisions::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Revision {
        fn get_column_ref(&self) -> &<revisions::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Revision {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> RevisionKey {
            RevisionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `revisions`.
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
    pub struct RevisionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `revisions` row from one key on its builder.
    pub trait SetRevisionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: RevisionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: RevisionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetRevisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = revisions::table>
            + ::diesel_builders::SetColumn<revisions::namespace_id>
            + ::diesel_builders::SetColumn<revisions::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: RevisionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<revisions::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<revisions::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `revisions` row from one key on its
    /// builder.
    pub trait TrySetRevisionKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: RevisionKey,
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
            key: RevisionKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetRevisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = revisions::table>
            + ::diesel_builders::TrySetColumn<revisions::namespace_id>
            + ::diesel_builders::TrySetColumn<revisions::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<revisions::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<revisions::id>>::Error>,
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
            key: RevisionKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<revisions::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<revisions::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<RevisionKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: RevisionKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<RevisionKey> for (revisions::namespace_id, revisions::id) {
        type Output =
            <(revisions::namespace_id, revisions::id) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: RevisionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(revisions, ::aps_resources::resources);
}
pub use revisions_model::*;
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
    /// Checks and sets the primary key of a `savepoints` row from one key on
    /// its builder.
    pub trait TrySetSavepointKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: SavepointKey,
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
            key: SavepointKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSavepointKey for T
    where
        T: ::diesel::associations::HasTable<Table = savepoints::table>
            + ::diesel_builders::TrySetColumn<savepoints::namespace_id>
            + ::diesel_builders::TrySetColumn<savepoints::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<savepoints::namespace_id>>::Error>,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<savepoints::id>>::Error>,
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
            key: SavepointKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<savepoints::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<savepoints::id>::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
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
pub mod submission_decisions_model {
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
    /// The closing decision of a submission, absent while the submission is
    /// open.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Submission
    ))]
    #[diesel(table_name = submission_decisions)]
    pub struct SubmissionDecision {
        /// Namespace of the decided submission.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the decided submission.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Resource category of the decided submission, always `submission`.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
        /// How the submission was closed, one of `accepted`, `dismissed` or
        /// `withdrawn`.
        #[infallible]
        #[diesel(
            sql_type = ::aps_authz_submission_outcome::sql_types::SubmissionOutcome
        )]
        outcome: ::aps_authz_submission_outcome::SubmissionOutcome,
        /// Identity of the user who decided, absent when an installation
        /// decided alone.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of the installation that decided, alone or acting for the
        /// user.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Identifier of the installation that decided, alone or acting for the
        /// user.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        decided_by_installation_id: Option<::rosetta_uuid::Uuid>,
        /// Time of the decision.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        decided_at: ::rosetta_utc::TimestampUTC,
        /// Namespace of the proposal the decision was taken on, which closing
        /// deletes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        proposal_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the proposal the decision was taken on, which closing
        /// deletes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        proposal_id: ::rosetta_uuid::Uuid,
    }
    impl ::diesel_builders::ValidateRecord<submission_decisions::table>
        for <submission_decisions::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(decided_by_installation_namespace_id), Some(decided_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    submission_decisions::decided_by_installation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    submission_decisions::decided_by_installation_id,
                >>::may_get_column_ref(self),
            ) && (*decided_by_installation_namespace_id).is_none()
                != (*decided_by_installation_id).is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::submission_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::submission_decisions::decided_by_installation_namespace_id::NAME,
                        crate::submission_decisions::decided_by_installation_id::NAME,
                    ],
                    "(decided_by_installation_namespace_id IS NULL) = (decided_by_installation_id IS NULL)",
                ));
            }
            if let (Some(decided_by_id), Some(decided_by_installation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    submission_decisions::decided_by_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    submission_decisions::decided_by_installation_id,
                >>::may_get_column_ref(self),
            ) && !((*decided_by_id).is_some() || (*decided_by_installation_id).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::submission_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::submission_decisions::decided_by_id::NAME,
                            crate::submission_decisions::decided_by_installation_id::NAME,
                        ],
                        "(decided_by_id IS NOT NULL) OR (decided_by_installation_id IS NOT NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for SubmissionDecision {
        fn get_column_ref(
            &self,
        ) -> &<submission_decisions::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for SubmissionDecision {
        fn get_column_ref(
            &self,
        ) -> &<submission_decisions::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl SubmissionDecision {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> SubmissionDecisionKey {
            SubmissionDecisionKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `submission_decisions`.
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
    pub struct SubmissionDecisionKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `submission_decisions` row from one key on its
    /// builder.
    pub trait SetSubmissionDecisionKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: SubmissionDecisionKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: SubmissionDecisionKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetSubmissionDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = submission_decisions::table>
            + ::diesel_builders::SetColumn<submission_decisions::namespace_id>
            + ::diesel_builders::SetColumn<submission_decisions::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: SubmissionDecisionKey) -> &mut Self {
            ::diesel_builders::SetColumn::<submission_decisions::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<submission_decisions::id>::set_column(self, key.id);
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
    /// Checks and sets the primary key of a `submission_decisions` row from one
    /// key on its builder.
    pub trait TrySetSubmissionDecisionKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: SubmissionDecisionKey,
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
            key: SubmissionDecisionKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetSubmissionDecisionKey for T
    where
        T: ::diesel::associations::HasTable<Table = submission_decisions::table>
            + ::diesel_builders::TrySetColumn<submission_decisions::namespace_id>
            + ::diesel_builders::TrySetColumn<submission_decisions::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<submission_decisions::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<submission_decisions::id>>::Error>,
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
            key: SubmissionDecisionKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<submission_decisions::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<submission_decisions::id>::try_set_column(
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
    impl From<SubmissionDecisionKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: SubmissionDecisionKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<SubmissionDecisionKey>
        for (submission_decisions::namespace_id, submission_decisions::id)
    {
        type Output = <(
            submission_decisions::namespace_id,
            submission_decisions::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: SubmissionDecisionKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        submission_decisions,
        ::aps_resources::resources
    );
}
pub use submission_decisions_model::*;
pub mod table_name_admitted_parents_model {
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
    /// Tables whose rows a model of another table may name as its parent model
    /// without extending them, such as the product a lot model belongs to. A
    /// model's parent sits on the model's table, a table it extends, or an
    /// admitted parent table of one of those or a table extending it. Each
    /// slice seeds the rows of the tables it creates.
    #[diesel(primary_key(table_name_id, parent_table_name_id))]
    #[table_model(foreign_key((table_name_id), (::aps_resources::table_names::id)))]
    #[table_model(
        foreign_key((parent_table_name_id), (::aps_resources::table_names::id))
    )]
    #[diesel(table_name = table_name_admitted_parents)]
    pub struct TableNameAdmittedParent {
        /// Table of the model naming the parent.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Table the parent model may sit on.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        parent_table_name_id: ::aps_public_table_kind::TableKind,
    }
    impl TableNameAdmittedParent {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> TableNameAdmittedParentKey {
            TableNameAdmittedParentKey {
                table_name_id: self.table_name_id,
                parent_table_name_id: self.parent_table_name_id,
            }
        }
    }
    /// The primary key of a row of `table_name_admitted_parents`.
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
    pub struct TableNameAdmittedParentKey {
        /// The `table_name_id` column of the key.
        pub table_name_id: ::aps_public_table_kind::TableKind,
        /// The `parent_table_name_id` column of the key.
        pub parent_table_name_id: ::aps_public_table_kind::TableKind,
    }
    /// Sets the primary key of a `table_name_admitted_parents` row from one key
    /// on its builder.
    pub trait SetTableNameAdmittedParentKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: TableNameAdmittedParentKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: TableNameAdmittedParentKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetTableNameAdmittedParentKey for T
    where
        T: ::diesel::associations::HasTable<Table = table_name_admitted_parents::table>
            + ::diesel_builders::SetColumn<table_name_admitted_parents::table_name_id>
            + ::diesel_builders::SetColumn<table_name_admitted_parents::parent_table_name_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: TableNameAdmittedParentKey) -> &mut Self {
            ::diesel_builders::SetColumn::<table_name_admitted_parents::table_name_id>::set_column(
                self,
                key.table_name_id,
            );
            ::diesel_builders::SetColumn::<
                table_name_admitted_parents::parent_table_name_id,
            >::set_column(self, key.parent_table_name_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<TableNameAdmittedParentKey>
        for (
            table_name_admitted_parents::table_name_id,
            table_name_admitted_parents::parent_table_name_id,
        )
    {
        type Output = <(
            table_name_admitted_parents::table_name_id,
            table_name_admitted_parents::parent_table_name_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::aps_public_table_kind::TableKind,
            ::aps_public_table_kind::TableKind,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: TableNameAdmittedParentKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.table_name_id, key.parent_table_name_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        table_name_admitted_parents,
        ::aps_resources::table_names
    );
}
pub use table_name_admitted_parents_model::*;
pub mod table_name_ancestors_model {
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
    /// Reflexive transitive closure of the APS table tree, one row for a table
    /// and every table it extends, so a row of a subtype table can be checked
    /// against the `table_name_id` of its root row. Each slice seeds the rows
    /// of the tables it creates.
    #[diesel(primary_key(descendant_table_name_id, ancestor_table_name_id))]
    #[table_model(
        foreign_key((descendant_table_name_id), (::aps_resources::table_names::id))
    )]
    #[table_model(
        foreign_key((ancestor_table_name_id), (::aps_resources::table_names::id))
    )]
    #[diesel(table_name = table_name_ancestors)]
    pub struct TableNameAncestor {
        /// Table whose ancestors the row lists.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        descendant_table_name_id: ::aps_public_table_kind::TableKind,
        /// Table the descendant extends, or the descendant itself.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        ancestor_table_name_id: ::aps_public_table_kind::TableKind,
    }
    impl TableNameAncestor {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> TableNameAncestorKey {
            TableNameAncestorKey {
                descendant_table_name_id: self.descendant_table_name_id,
                ancestor_table_name_id: self.ancestor_table_name_id,
            }
        }
    }
    /// The primary key of a row of `table_name_ancestors`.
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
    pub struct TableNameAncestorKey {
        /// The `descendant_table_name_id` column of the key.
        pub descendant_table_name_id: ::aps_public_table_kind::TableKind,
        /// The `ancestor_table_name_id` column of the key.
        pub ancestor_table_name_id: ::aps_public_table_kind::TableKind,
    }
    /// Sets the primary key of a `table_name_ancestors` row from one key on its
    /// builder.
    pub trait SetTableNameAncestorKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: TableNameAncestorKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: TableNameAncestorKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetTableNameAncestorKey for T
    where
        T: ::diesel::associations::HasTable<Table = table_name_ancestors::table>
            + ::diesel_builders::SetColumn<table_name_ancestors::descendant_table_name_id>
            + ::diesel_builders::SetColumn<table_name_ancestors::ancestor_table_name_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: TableNameAncestorKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                table_name_ancestors::descendant_table_name_id,
            >::set_column(self, key.descendant_table_name_id);
            ::diesel_builders::SetColumn::<
                table_name_ancestors::ancestor_table_name_id,
            >::set_column(self, key.ancestor_table_name_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<TableNameAncestorKey>
        for (
            table_name_ancestors::descendant_table_name_id,
            table_name_ancestors::ancestor_table_name_id,
        )
    {
        type Output = <(
            table_name_ancestors::descendant_table_name_id,
            table_name_ancestors::ancestor_table_name_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::aps_public_table_kind::TableKind,
            ::aps_public_table_kind::TableKind,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: TableNameAncestorKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.descendant_table_name_id, key.ancestor_table_name_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        table_name_ancestors,
        ::aps_resources::table_names
    );
}
pub use table_name_ancestors_model::*;
pub mod table_names_model {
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
    /// Registry of APS tables, named by the `table_name_id` column of every
    /// root row so a client can resolve the most concrete table holding a
    /// `resource`.
    #[table_model(foreign_key((instance_table_name_id), (table_names::id)))]
    #[diesel(table_name = table_names)]
    pub struct TableName {
        /// Name of the APS table.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        id: ::aps_public_table_kind::TableKind,
        /// Table holding the instances of an asset model or procedure template
        /// table's rows, the asset table whose model column references the
        /// model table or the procedure table of a procedure template table.
        /// NULL for every other table. The slice creating the instance table
        /// seeds it.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        instance_table_name_id: Option<::aps_public_table_kind::TableKind>,
    }
}
pub use table_names_model::*;
