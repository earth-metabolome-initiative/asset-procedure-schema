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
/// Hierarchical authorization resources with organization scope and inherited
/// archive state.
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
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    parent_namespace_id: Option<::rosetta_uuid::Uuid>,
    /// Identifier of the parent resource within the same organization.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    parent_id: Option<::rosetta_uuid::Uuid>,
    /// Parent category used to constrain the resource hierarchy.
    #[table_model(generated)]
    #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
    parent_kind: Option<::aps_authz_resource_kind::ResourceKind>,
    /// Identity of the user who created an ownable or a fork, absent when an
    /// installation created it alone.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    created_by_id: Option<::rosetta_uuid::Uuid>,
    /// Namespace of the installation that created an ownable or a fork, alone
    /// or acting for the user.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    created_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
    /// Identifier of the installation that created an ownable or a fork, alone
    /// or acting for the user.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    created_by_installation_id: Option<::rosetta_uuid::Uuid>,
    /// Time of direct archival, absent when the resource is not directly
    /// archived.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    archived_at: Option<::rosetta_utc::TimestampUTC>,
    /// Parent archive state maintained through cascading updates.
    #[table_model(generated)]
    parent_archived: bool,
    /// Whether archival is inherited, constrained to match the parent archive
    /// state.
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
::diesel_builders::prelude::unique_index!(resources::namespace_id, resources::id, resources::kind);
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
::diesel_builders::prelude::unique_index!(
    resources::organization_namespace_id,
    resources::organization_id,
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
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                resources::parent_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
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
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                resources::parent_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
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
            <Self as diesel_builders::MayGetColumn<resources::parent_id>>::may_get_column_ref(self)
                .or(Some(&None)),
        ) && (*kind == ::aps_authz_resource_kind::ResourceKind::Organization)
            != (*parent_id).is_none()
        {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::resources::kind::NAME, crate::resources::parent_id::NAME],
                "(kind = 'organization'::authz.resource_kind) = (parent_id IS NULL)",
            ));
        }
        if let (
            Some(created_by_installation_namespace_id),
            Some(created_by_installation_id),
        ) = (
            <Self as diesel_builders::MayGetColumn<
                resources::created_by_installation_namespace_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                resources::created_by_installation_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        )
            && (*created_by_installation_namespace_id).is_none()
                != (*created_by_installation_id).is_none()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::resources::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::resources::created_by_installation_namespace_id::NAME,
                        crate::resources::created_by_installation_id::NAME,
                    ],
                    "(created_by_installation_namespace_id IS NULL) = (created_by_installation_id IS NULL)",
                ),
            );
        }
        if let (Some(kind), Some(created_by_id), Some(created_by_installation_id)) = (
            <Self as diesel_builders::MayGetColumn<
                resources::kind,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                resources::created_by_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                resources::created_by_installation_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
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
    /// Returns the key of the `organizations` row that foreign key `resources
    /// (organization_namespace_id, organization_id) REFERENCES organizations
    /// (namespace_id, id)` references.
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
        ::diesel_builders::SetColumn::<resources::namespace_id>::set_column(self, key.namespace_id);
        ::diesel_builders::SetColumn::<resources::id>::set_column(self, key.id);
        self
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
::diesel::allow_tables_to_appear_in_same_query!(resources, ::aps_organizations::organizations);
