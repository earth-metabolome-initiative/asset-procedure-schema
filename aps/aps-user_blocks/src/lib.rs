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
/// Organization-specific access blocks for user identities.
#[diesel(primary_key(organization_namespace_id, organization_id, user_id))]
#[diesel(table_name = user_blocks)]
pub struct UserBlock {
    /// Namespace of the organization applying the user block.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    organization_namespace_id: ::rosetta_uuid::Uuid,
    /// Identifier of the organization applying the user block.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    organization_id: ::rosetta_uuid::Uuid,
    /// Identity of the blocked user.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    user_id: ::rosetta_uuid::Uuid,
    /// User block expiration time, absent for an indefinite block.
    #[table_model(database_default)]
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    expires_at: Option<::rosetta_utc::TimestampUTC>,
}
impl UserBlock {
    /// Returns the primary key of this row.
    #[inline]
    #[must_use]
    pub fn key(&self) -> UserBlockKey {
        UserBlockKey {
            organization_namespace_id: self.organization_namespace_id,
            organization_id: self.organization_id,
            user_id: self.user_id,
        }
    }
}
/// The primary key of a row of `user_blocks`.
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
pub struct UserBlockKey {
    /// The `organization_namespace_id` column of the key.
    pub organization_namespace_id: ::rosetta_uuid::Uuid,
    /// The `organization_id` column of the key.
    pub organization_id: ::rosetta_uuid::Uuid,
    /// The `user_id` column of the key.
    pub user_id: ::rosetta_uuid::Uuid,
}
/// Sets the primary key of a `user_blocks` row from one key on its builder.
pub trait SetUserBlockKey: Sized {
    /// Sets every column of the primary key from `key`.
    fn key_ref(&mut self, key: UserBlockKey) -> &mut Self;
    /// Sets every column of the primary key from `key`.
    #[inline]
    #[must_use]
    fn key(mut self, key: UserBlockKey) -> Self {
        self.key_ref(key);
        self
    }
}
impl<T> SetUserBlockKey for T
where
    T: ::diesel::associations::HasTable<Table = user_blocks::table>
        + ::diesel_builders::SetColumn<user_blocks::organization_namespace_id>
        + ::diesel_builders::SetColumn<user_blocks::organization_id>
        + ::diesel_builders::SetColumn<user_blocks::user_id>,
{
    #[inline]
    fn key_ref(&mut self, key: UserBlockKey) -> &mut Self {
        ::diesel_builders::SetColumn::<user_blocks::organization_namespace_id>::set_column(
            self,
            key.organization_namespace_id,
        );
        ::diesel_builders::SetColumn::<user_blocks::organization_id>::set_column(
            self,
            key.organization_id,
        );
        ::diesel_builders::SetColumn::<user_blocks::user_id>::set_column(self, key.user_id);
        self
    }
}
impl ::diesel::expression_methods::EqAll<UserBlockKey>
    for (user_blocks::organization_namespace_id, user_blocks::organization_id, user_blocks::user_id)
{
    type Output = <(
        user_blocks::organization_namespace_id,
        user_blocks::organization_id,
        user_blocks::user_id,
    ) as ::diesel::expression_methods::EqAll<(
        ::rosetta_uuid::Uuid,
        ::rosetta_uuid::Uuid,
        ::rosetta_uuid::Uuid,
    )>>::Output;
    #[inline]
    fn eq_all(self, key: UserBlockKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(
            self,
            (key.organization_namespace_id, key.organization_id, key.user_id),
        )
    }
}
