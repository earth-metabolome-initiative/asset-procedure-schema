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
    #[table_model(database_default)]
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
            <Self as diesel_builders::MayGetColumn<grants::grantee_kind>>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<grants::role>>::may_get_column_ref(self),
        ) && !(((*grantee_kind != ::aps_authz_grantee_kind::GranteeKind::Everyone)
            && (*grantee_kind != ::aps_authz_grantee_kind::GranteeKind::SignedIn)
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
            (key.resource_namespace_id, key.resource_id, key.grantee_namespace_id, key.grantee_id),
        )
    }
}
::diesel::allow_tables_to_appear_in_same_query!(grants, ::aps_organizations::grantees);
::diesel::allow_tables_to_appear_in_same_query!(grants, ::aps_resources::resources);
