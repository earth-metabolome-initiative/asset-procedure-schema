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
/// plant species), assets are the tracked things themselves. Both are connetto
/// `resources` of kind `'ownable'` living in one project, whose name is unique
/// within that project.
#[table_model(ancestors(aps_resources::resources))]
#[table_model(error = ::validation_errors::ValidationError)]
#[table_model(record_error = ::validation_errors::ValidationError)]
#[diesel(belongs_to(aps_table_names::TableName, foreign_key = table_name_id))]
#[diesel(primary_key(namespace_id, id))]
#[table_model(
    foreign_key(
        (namespace_id, id),
        (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
    )
)]
#[table_model(foreign_key((table_name_id), (::aps_table_names::table_names::id)))]
#[table_model(
    foreign_key(
        (drawing_namespace_id, drawing_id),
        (::aps_table_names::drawings::namespace_id, ::aps_table_names::drawings::id)
    )
)]
#[table_model(
    foreign_key(
        (drawing_namespace_id, drawing_id, drawing_archived),
        (
            ::aps_table_names::drawings::namespace_id,
            ::aps_table_names::drawings::id,
            ::aps_table_names::drawings::archived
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
    /// Drawing showing the model, absent when the nearest ancestor setting one
    /// shows it.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    drawing_id: Option<::rosetta_uuid::Uuid>,
    /// `part-NAME` group of the drawing showing the model alone, absent when
    /// the nearest ancestor setting one names it or the whole drawing shows the
    /// model.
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
    /// Whether a published template named or a run bound the model or one below
    /// it, which freezes its property values.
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
    fn validate_column(kind: &::aps_authz_resource_kind::ResourceKind) -> Result<(), Self::Error> {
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
        if let (Some(parent_model_id), Some(parent_model_organization_namespace_id)) = (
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
        ) && (*parent_model_organization_id).is_none() != (*parent_model_id).is_none()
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
    fn get_column_ref(&self) -> &<asset_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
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
    /// (drawing_namespace_id, drawing_id) REFERENCES drawings (namespace_id,
    /// id)` references, or `None` while one of its columns is null.
    #[inline]
    #[must_use]
    pub fn drawing_key(&self) -> Option<::aps_table_names::DrawingKey> {
        Some(::aps_table_names::DrawingKey {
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
/// Sets the primary key of a `asset_models` row from one key on its builder.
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
        ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(self, key.id);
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
    type Output =
        <(asset_models::namespace_id, asset_models::id) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
    #[inline]
    fn eq_all(self, key: AssetModelKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
    }
}
/// Sets the `drawing_namespace_id, drawing_id` columns of a `asset_models` row
/// from one key on its builder.
pub trait SetAssetModelDrawingKey: Sized {
    /// Sets `drawing_namespace_id`, `drawing_id` from `key`.
    fn drawing_key_ref(&mut self, key: ::aps_table_names::DrawingKey) -> &mut Self;
    /// Sets `drawing_namespace_id`, `drawing_id` from `key`.
    #[inline]
    #[must_use]
    fn drawing_key(mut self, key: ::aps_table_names::DrawingKey) -> Self {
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
    fn drawing_key_ref(&mut self, key: ::aps_table_names::DrawingKey) -> &mut Self {
        ::diesel_builders::SetColumn::<asset_models::drawing_namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<asset_models::drawing_id>::set_column(self, key.id);
        self
    }
}
::diesel::allow_tables_to_appear_in_same_query!(asset_models, ::aps_table_names::drawings);
::diesel::allow_tables_to_appear_in_same_query!(asset_models, ::aps_resources::resources);
::diesel::allow_tables_to_appear_in_same_query!(asset_models, ::aps_table_names::table_names);
