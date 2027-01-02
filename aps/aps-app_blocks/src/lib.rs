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
/// Platform access blocks for registered application identities.
#[diesel(primary_key(app_namespace_id, app_id))]
#[diesel(table_name = app_blocks)]
pub struct AppBlock {
    /// Namespace of the blocked application.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    app_namespace_id: ::rosetta_uuid::Uuid,
    /// Identifier of the blocked application.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    app_id: ::rosetta_uuid::Uuid,
    /// Application block expiration time, absent for an indefinite block.
    #[table_model(database_default)]
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    expires_at: Option<::rosetta_utc::TimestampUTC>,
}
impl AppBlock {
    /// Returns the primary key of this row.
    #[inline]
    #[must_use]
    pub fn key(&self) -> AppBlockKey {
        AppBlockKey { app_namespace_id: self.app_namespace_id, app_id: self.app_id }
    }
}
/// The primary key of a row of `app_blocks`.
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
pub struct AppBlockKey {
    /// The `app_namespace_id` column of the key.
    pub app_namespace_id: ::rosetta_uuid::Uuid,
    /// The `app_id` column of the key.
    pub app_id: ::rosetta_uuid::Uuid,
}
/// Sets the primary key of a `app_blocks` row from one key on its builder.
pub trait SetAppBlockKey: Sized {
    /// Sets every column of the primary key from `key`.
    fn key_ref(&mut self, key: AppBlockKey) -> &mut Self;
    /// Sets every column of the primary key from `key`.
    #[inline]
    #[must_use]
    fn key(mut self, key: AppBlockKey) -> Self {
        self.key_ref(key);
        self
    }
}
impl<T> SetAppBlockKey for T
where
    T: ::diesel::associations::HasTable<Table = app_blocks::table>
        + ::diesel_builders::SetColumn<app_blocks::app_namespace_id>
        + ::diesel_builders::SetColumn<app_blocks::app_id>,
{
    #[inline]
    fn key_ref(&mut self, key: AppBlockKey) -> &mut Self {
        ::diesel_builders::SetColumn::<app_blocks::app_namespace_id>::set_column(
            self,
            key.app_namespace_id,
        );
        ::diesel_builders::SetColumn::<app_blocks::app_id>::set_column(self, key.app_id);
        self
    }
}
impl ::diesel::expression_methods::EqAll<AppBlockKey>
    for (app_blocks::app_namespace_id, app_blocks::app_id)
{
    type Output = <(
        app_blocks::app_namespace_id,
        app_blocks::app_id,
    ) as ::diesel::expression_methods::EqAll<
        (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
    >>::Output;
    #[inline]
    fn eq_all(self, key: AppBlockKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(self, (key.app_namespace_id, key.app_id))
    }
}
