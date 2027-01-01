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
    ::diesel::Associations,
    ::diesel_builders::prelude::TableModel,
)]
/// Resource roles granted directly to individual users.
#[diesel(belongs_to(aps_users::User, foreign_key = user_id))]
#[diesel(primary_key(resource_namespace_id, resource_id, user_id))]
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
#[table_model(foreign_key((user_id), (::aps_users::users::id)))]
#[diesel(table_name = user_grants)]
pub struct UserGrant {
    /// Namespace of the resource covered by the user grant.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    resource_namespace_id: ::rosetta_uuid::Uuid,
    /// Identifier of the resource covered by the user grant.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    resource_id: ::rosetta_uuid::Uuid,
    /// Kind of the resource covered by the user grant.
    #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
    resource_kind: ::aps_authz_resource_kind::ResourceKind,
    /// Namespace of the organization containing the granted resource.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    organization_namespace_id: ::rosetta_uuid::Uuid,
    /// Identifier of the organization containing the granted resource.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    organization_id: ::rosetta_uuid::Uuid,
    /// Identity of the user receiving access.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    user_id: ::rosetta_uuid::Uuid,
    /// User access level, one of `reader`, `writer` or `admin`.
    #[diesel(sql_type = ::aps_authz_role::sql_types::Role)]
    role: ::aps_authz_role::Role,
    /// User grant expiration time, absent for indefinite access.
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    expires_at: Option<::rosetta_utc::TimestampUTC>,
    /// Resource archive state maintained through cascading updates.
    #[table_model(generated)]
    resource_archived: bool,
}
impl UserGrant {
    /// Returns the primary key of this row.
    #[inline]
    #[must_use]
    pub fn key(&self) -> UserGrantKey {
        UserGrantKey {
            resource_namespace_id: self.resource_namespace_id,
            resource_id: self.resource_id,
            user_id: self.user_id,
        }
    }
}
/// The primary key of a row of `user_grants`.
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
pub struct UserGrantKey {
    /// The `resource_namespace_id` column of the key.
    pub resource_namespace_id: ::rosetta_uuid::Uuid,
    /// The `resource_id` column of the key.
    pub resource_id: ::rosetta_uuid::Uuid,
    /// The `user_id` column of the key.
    pub user_id: ::rosetta_uuid::Uuid,
}
/// Sets the primary key of a `user_grants` row from one key on its builder.
pub trait SetUserGrantKey: Sized {
    /// Sets every column of the primary key from `key`.
    fn key_ref(&mut self, key: UserGrantKey) -> &mut Self;
    /// Sets every column of the primary key from `key`.
    #[inline]
    #[must_use]
    fn key(mut self, key: UserGrantKey) -> Self {
        self.key_ref(key);
        self
    }
}
impl<T> SetUserGrantKey for T
where
    T: ::diesel::associations::HasTable<Table = user_grants::table>
        + ::diesel_builders::SetColumn<user_grants::resource_namespace_id>
        + ::diesel_builders::SetColumn<user_grants::resource_id>
        + ::diesel_builders::SetColumn<user_grants::user_id>,
{
    #[inline]
    fn key_ref(&mut self, key: UserGrantKey) -> &mut Self {
        ::diesel_builders::SetColumn::<user_grants::resource_namespace_id>::set_column(
            self,
            key.resource_namespace_id,
        );
        ::diesel_builders::SetColumn::<user_grants::resource_id>::set_column(self, key.resource_id);
        ::diesel_builders::SetColumn::<user_grants::user_id>::set_column(self, key.user_id);
        self
    }
}
impl ::diesel::expression_methods::EqAll<UserGrantKey>
    for (user_grants::resource_namespace_id, user_grants::resource_id, user_grants::user_id)
{
    type Output = <(
        user_grants::resource_namespace_id,
        user_grants::resource_id,
        user_grants::user_id,
    ) as ::diesel::expression_methods::EqAll<(
        ::rosetta_uuid::Uuid,
        ::rosetta_uuid::Uuid,
        ::rosetta_uuid::Uuid,
    )>>::Output;
    #[inline]
    fn eq_all(self, key: UserGrantKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(
            self,
            (key.resource_namespace_id, key.resource_id, key.user_id),
        )
    }
}
::diesel::allow_tables_to_appear_in_same_query!(user_grants, ::aps_resources::resources);
::diesel::allow_tables_to_appear_in_same_query!(user_grants, ::aps_users::users);
