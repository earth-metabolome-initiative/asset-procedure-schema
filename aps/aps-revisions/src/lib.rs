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
/// Order of the published copies of a live root, the highest numbered being the
/// newest.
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
    /// Position of the revision among its live root's revisions, starting at
    /// one.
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
        ::diesel_builders::SetColumn::<revisions::namespace_id>::set_column(self, key.namespace_id);
        ::diesel_builders::SetColumn::<revisions::id>::set_column(self, key.id);
        ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(self, key.id);
        self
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
