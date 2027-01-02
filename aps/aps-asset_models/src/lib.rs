#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_asset_models;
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
    #[diesel(belongs_to(aps_table_names::TableName, foreign_key = table_name_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((table_name_id), (::aps_table_names::table_names::id)))]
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
        #[table_model(database_default)]
        description: Option<String>,
        /// `part-NAME` group showing the model alone in every view of it,
        /// absent when the nearest ancestor setting one names it or the whole
        /// drawings show the model.
        #[table_model(database_default)]
        drawing_part: Option<String>,
        /// Namespace of `parent_model_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// More general model this one specialises. Immutable, so the rows of
        /// `asset_model_ancestors` never go stale.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `parent_model_organization_id`.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_model_organization_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// connetto organization owning the row named by `parent_model_id`.
        #[table_model(database_default)]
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
        /// Whether a published template named or a run bound the model or one
        /// below it, which freezes its property values.
        #[table_model(database_default)]
        #[infallible]
        properties_frozen: bool,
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
            if let (
                Some(parent_model_id),
                Some(parent_model_organization_namespace_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_organization_namespace_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_organization_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    asset_models::parent_model_id,
                >>::may_get_column_ref(self)
                    .or(Some(&None)),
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
    ::diesel::allow_tables_to_appear_in_same_query!(asset_models, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(asset_models, ::aps_table_names::table_names);
}
pub use asset_models_model::*;
pub mod drawing_pose_requests_model {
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
    /// Requests of devices for poses `drawing_poses` lacks, each naming the
    /// models the lab scenes show. The service deletes a request once its poses
    /// are stored.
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
            (ball_model_namespace_id, ball_model_id),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (centrifuge_model_namespace_id, centrifuge_model_id),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (dispenser_model_namespace_id, dispenser_model_id),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (mill_model_namespace_id, mill_model_id),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (rack_model_namespace_id, rack_model_id),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (sample_model_namespace_id, sample_model_id),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (solvent_model_namespace_id, solvent_model_id),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (vial_model_namespace_id, vial_model_id),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id
            )
        )
    )]
    #[diesel(table_name = drawing_pose_requests)]
    pub struct DrawingPoseRequest {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the request.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization the poses are stored for.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `ball_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the milling balls.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        ball_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `centrifuge_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuge_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the centrifuge.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        centrifuge_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `dispenser_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        dispenser_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the solvent dispenser.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        dispenser_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `mill_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        mill_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the ball mill.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        mill_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `rack_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rack_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the vial rack.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        rack_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sample_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the milled sample.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `solvent_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        solvent_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the solvent.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        solvent_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `vial_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        vial_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model of the vial.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        vial_model_id: ::rosetta_uuid::Uuid,
    }
    impl DrawingPoseRequest {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DrawingPoseRequestKey {
            DrawingPoseRequestKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `organizations` row that foreign key
        /// `drawing_pose_requests (organization_namespace_id, organization_id)
        /// REFERENCES organizations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
            ::aps_organizations::OrganizationKey {
                namespace_id: self.organization_namespace_id,
                id: self.organization_id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `drawing_pose_requests (ball_model_namespace_id, ball_model_id)
        /// REFERENCES asset_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn ball_model_key(&self) -> ::aps_asset_models::AssetModelKey {
            ::aps_asset_models::AssetModelKey {
                namespace_id: self.ball_model_namespace_id,
                id: self.ball_model_id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `drawing_pose_requests (centrifuge_model_namespace_id,
        /// centrifuge_model_id) REFERENCES asset_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn centrifuge_model_key(&self) -> ::aps_asset_models::AssetModelKey {
            ::aps_asset_models::AssetModelKey {
                namespace_id: self.centrifuge_model_namespace_id,
                id: self.centrifuge_model_id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `drawing_pose_requests (dispenser_model_namespace_id,
        /// dispenser_model_id) REFERENCES asset_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn dispenser_model_key(&self) -> ::aps_asset_models::AssetModelKey {
            ::aps_asset_models::AssetModelKey {
                namespace_id: self.dispenser_model_namespace_id,
                id: self.dispenser_model_id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `drawing_pose_requests (mill_model_namespace_id, mill_model_id)
        /// REFERENCES asset_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn mill_model_key(&self) -> ::aps_asset_models::AssetModelKey {
            ::aps_asset_models::AssetModelKey {
                namespace_id: self.mill_model_namespace_id,
                id: self.mill_model_id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `drawing_pose_requests (rack_model_namespace_id, rack_model_id)
        /// REFERENCES asset_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn rack_model_key(&self) -> ::aps_asset_models::AssetModelKey {
            ::aps_asset_models::AssetModelKey {
                namespace_id: self.rack_model_namespace_id,
                id: self.rack_model_id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `drawing_pose_requests (sample_model_namespace_id, sample_model_id)
        /// REFERENCES asset_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn sample_model_key(&self) -> ::aps_asset_models::AssetModelKey {
            ::aps_asset_models::AssetModelKey {
                namespace_id: self.sample_model_namespace_id,
                id: self.sample_model_id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `drawing_pose_requests (solvent_model_namespace_id,
        /// solvent_model_id) REFERENCES asset_models (namespace_id, id)`
        /// references.
        #[inline]
        #[must_use]
        pub fn solvent_model_key(&self) -> ::aps_asset_models::AssetModelKey {
            ::aps_asset_models::AssetModelKey {
                namespace_id: self.solvent_model_namespace_id,
                id: self.solvent_model_id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key
        /// `drawing_pose_requests (vial_model_namespace_id, vial_model_id)
        /// REFERENCES asset_models (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn vial_model_key(&self) -> ::aps_asset_models::AssetModelKey {
            ::aps_asset_models::AssetModelKey {
                namespace_id: self.vial_model_namespace_id,
                id: self.vial_model_id,
            }
        }
    }
    /// The primary key of a row of `drawing_pose_requests`.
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
    pub struct DrawingPoseRequestKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `drawing_pose_requests` row from one key on
    /// its builder.
    pub trait SetDrawingPoseRequestKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DrawingPoseRequestKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DrawingPoseRequestKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDrawingPoseRequestKey for T
    where
        T: ::diesel::associations::HasTable<Table = drawing_pose_requests::table>
            + ::diesel_builders::SetColumn<drawing_pose_requests::namespace_id>
            + ::diesel_builders::SetColumn<drawing_pose_requests::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DrawingPoseRequestKey) -> &mut Self {
            ::diesel_builders::SetColumn::<drawing_pose_requests::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<drawing_pose_requests::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<DrawingPoseRequestKey>
        for (drawing_pose_requests::namespace_id, drawing_pose_requests::id)
    {
        type Output = <(
            drawing_pose_requests::namespace_id,
            drawing_pose_requests::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: DrawingPoseRequestKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `drawing_pose_requests` row from one key on its builder.
    pub trait SetDrawingPoseRequestOrganizationKey: Sized {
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
    impl<T> SetDrawingPoseRequestOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<drawing_pose_requests::organization_namespace_id>
            + ::diesel_builders::SetColumn<drawing_pose_requests::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                drawing_pose_requests::organization_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<drawing_pose_requests::organization_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `ball_model_namespace_id, ball_model_id` columns of a
    /// `drawing_pose_requests` row from one key on its builder.
    pub trait SetDrawingPoseRequestBallModelKey: Sized {
        /// Sets `ball_model_namespace_id`, `ball_model_id` from `key`.
        fn ball_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
        /// Sets `ball_model_namespace_id`, `ball_model_id` from `key`.
        #[inline]
        #[must_use]
        fn ball_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
            self.ball_model_key_ref(key);
            self
        }
    }
    impl<T> SetDrawingPoseRequestBallModelKey for T
    where
        T: ::diesel_builders::SetColumn<drawing_pose_requests::ball_model_namespace_id>
            + ::diesel_builders::SetColumn<drawing_pose_requests::ball_model_id>,
    {
        #[inline]
        fn ball_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                drawing_pose_requests::ball_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<drawing_pose_requests::ball_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `centrifuge_model_namespace_id, centrifuge_model_id` columns of
    /// a `drawing_pose_requests` row from one key on its builder.
    pub trait SetDrawingPoseRequestCentrifugeModelKey: Sized {
        /// Sets `centrifuge_model_namespace_id`, `centrifuge_model_id` from
        /// `key`.
        fn centrifuge_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey)
        -> &mut Self;
        /// Sets `centrifuge_model_namespace_id`, `centrifuge_model_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn centrifuge_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
            self.centrifuge_model_key_ref(key);
            self
        }
    }
    impl<T> SetDrawingPoseRequestCentrifugeModelKey for T
    where
        T: ::diesel_builders::SetColumn<drawing_pose_requests::centrifuge_model_namespace_id>
            + ::diesel_builders::SetColumn<drawing_pose_requests::centrifuge_model_id>,
    {
        #[inline]
        fn centrifuge_model_key_ref(
            &mut self,
            key: ::aps_asset_models::AssetModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                drawing_pose_requests::centrifuge_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<drawing_pose_requests::centrifuge_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `dispenser_model_namespace_id, dispenser_model_id` columns of a
    /// `drawing_pose_requests` row from one key on its builder.
    pub trait SetDrawingPoseRequestDispenserModelKey: Sized {
        /// Sets `dispenser_model_namespace_id`, `dispenser_model_id` from
        /// `key`.
        fn dispenser_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
        /// Sets `dispenser_model_namespace_id`, `dispenser_model_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn dispenser_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
            self.dispenser_model_key_ref(key);
            self
        }
    }
    impl<T> SetDrawingPoseRequestDispenserModelKey for T
    where
        T: ::diesel_builders::SetColumn<drawing_pose_requests::dispenser_model_namespace_id>
            + ::diesel_builders::SetColumn<drawing_pose_requests::dispenser_model_id>,
    {
        #[inline]
        fn dispenser_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                drawing_pose_requests::dispenser_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<drawing_pose_requests::dispenser_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `mill_model_namespace_id, mill_model_id` columns of a
    /// `drawing_pose_requests` row from one key on its builder.
    pub trait SetDrawingPoseRequestMillModelKey: Sized {
        /// Sets `mill_model_namespace_id`, `mill_model_id` from `key`.
        fn mill_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
        /// Sets `mill_model_namespace_id`, `mill_model_id` from `key`.
        #[inline]
        #[must_use]
        fn mill_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
            self.mill_model_key_ref(key);
            self
        }
    }
    impl<T> SetDrawingPoseRequestMillModelKey for T
    where
        T: ::diesel_builders::SetColumn<drawing_pose_requests::mill_model_namespace_id>
            + ::diesel_builders::SetColumn<drawing_pose_requests::mill_model_id>,
    {
        #[inline]
        fn mill_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                drawing_pose_requests::mill_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<drawing_pose_requests::mill_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `rack_model_namespace_id, rack_model_id` columns of a
    /// `drawing_pose_requests` row from one key on its builder.
    pub trait SetDrawingPoseRequestRackModelKey: Sized {
        /// Sets `rack_model_namespace_id`, `rack_model_id` from `key`.
        fn rack_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
        /// Sets `rack_model_namespace_id`, `rack_model_id` from `key`.
        #[inline]
        #[must_use]
        fn rack_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
            self.rack_model_key_ref(key);
            self
        }
    }
    impl<T> SetDrawingPoseRequestRackModelKey for T
    where
        T: ::diesel_builders::SetColumn<drawing_pose_requests::rack_model_namespace_id>
            + ::diesel_builders::SetColumn<drawing_pose_requests::rack_model_id>,
    {
        #[inline]
        fn rack_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                drawing_pose_requests::rack_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<drawing_pose_requests::rack_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `sample_model_namespace_id, sample_model_id` columns of a
    /// `drawing_pose_requests` row from one key on its builder.
    pub trait SetDrawingPoseRequestSampleModelKey: Sized {
        /// Sets `sample_model_namespace_id`, `sample_model_id` from `key`.
        fn sample_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
        /// Sets `sample_model_namespace_id`, `sample_model_id` from `key`.
        #[inline]
        #[must_use]
        fn sample_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
            self.sample_model_key_ref(key);
            self
        }
    }
    impl<T> SetDrawingPoseRequestSampleModelKey for T
    where
        T: ::diesel_builders::SetColumn<drawing_pose_requests::sample_model_namespace_id>
            + ::diesel_builders::SetColumn<drawing_pose_requests::sample_model_id>,
    {
        #[inline]
        fn sample_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                drawing_pose_requests::sample_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<drawing_pose_requests::sample_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `solvent_model_namespace_id, solvent_model_id` columns of a
    /// `drawing_pose_requests` row from one key on its builder.
    pub trait SetDrawingPoseRequestSolventModelKey: Sized {
        /// Sets `solvent_model_namespace_id`, `solvent_model_id` from `key`.
        fn solvent_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
        /// Sets `solvent_model_namespace_id`, `solvent_model_id` from `key`.
        #[inline]
        #[must_use]
        fn solvent_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
            self.solvent_model_key_ref(key);
            self
        }
    }
    impl<T> SetDrawingPoseRequestSolventModelKey for T
    where
        T: ::diesel_builders::SetColumn<drawing_pose_requests::solvent_model_namespace_id>
            + ::diesel_builders::SetColumn<drawing_pose_requests::solvent_model_id>,
    {
        #[inline]
        fn solvent_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                drawing_pose_requests::solvent_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<drawing_pose_requests::solvent_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    /// Sets the `vial_model_namespace_id, vial_model_id` columns of a
    /// `drawing_pose_requests` row from one key on its builder.
    pub trait SetDrawingPoseRequestVialModelKey: Sized {
        /// Sets `vial_model_namespace_id`, `vial_model_id` from `key`.
        fn vial_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
        /// Sets `vial_model_namespace_id`, `vial_model_id` from `key`.
        #[inline]
        #[must_use]
        fn vial_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
            self.vial_model_key_ref(key);
            self
        }
    }
    impl<T> SetDrawingPoseRequestVialModelKey for T
    where
        T: ::diesel_builders::SetColumn<drawing_pose_requests::vial_model_namespace_id>
            + ::diesel_builders::SetColumn<drawing_pose_requests::vial_model_id>,
    {
        #[inline]
        fn vial_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                drawing_pose_requests::vial_model_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<drawing_pose_requests::vial_model_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        drawing_pose_requests,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        drawing_pose_requests,
        ::aps_organizations::organizations
    );
}
pub use drawing_pose_requests_model::*;
