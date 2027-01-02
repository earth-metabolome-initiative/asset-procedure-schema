#[derive(
    Clone,
    Debug,
    Hash,
    Eq,
    PartialEq,
    ::serde::Serialize,
    ::serde::Deserialize,
    ::diesel::Queryable,
    ::diesel::Selectable,
    ::diesel::Identifiable,
    ::diesel_builders::prelude::TableModel,
)]
/// Changes to users, organizations and platform operators, which no
/// organization can hold, since deleting an organization removes its admins.
#[table_model(error = ::validation_errors::ValidationError)]
#[table_model(record_error = ::validation_errors::ValidationError)]
#[table_model(surrogate_key)]
#[diesel(table_name = platform_audit_events)]
pub struct PlatformAuditEvent {
    /// Database-generated identifier for the platform audit event.
    id: i64,
    /// Time at which the audited platform change occurred.
    #[infallible]
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    at: ::rosetta_utc::TimestampUTC,
    /// User identity associated with the platform change, when present.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    actor_id: Option<::rosetta_uuid::Uuid>,
    /// Namespace of the installation acting on the platform, when present.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    installation_namespace_id: Option<::rosetta_uuid::Uuid>,
    /// Identifier of the installation acting on the platform, when present.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    installation_id: Option<::rosetta_uuid::Uuid>,
    /// Name of the changed platform table, limited to 63 characters.
    table_name: String,
    /// Recorded platform operation, one of `INSERT`, `UPDATE` or `DELETE`.
    #[infallible]
    #[diesel(sql_type = ::aps_authz_audit_operation::sql_types::AuditOperation)]
    operation: ::aps_authz_audit_operation::AuditOperation,
    /// Platform row contents before the change, absent for an `INSERT`.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::diesel::sql_types::Jsonb)]
    old_row: Option<::serde_json::Value>,
    /// Platform row contents after the change, absent for a `DELETE`.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::diesel::sql_types::Jsonb)]
    new_row: Option<::serde_json::Value>,
}
impl ::diesel_builders::ValidateColumn<platform_audit_events::table_name>
    for <platform_audit_events::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(table_name: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if table_name.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::platform_audit_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::platform_audit_events::table_name::NAME,
            ));
        }
        if table_name.chars().count() > 63usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::platform_audit_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::platform_audit_events::table_name::NAME,
                63usize,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateRecord<platform_audit_events::table>
    for <platform_audit_events::table as ::diesel_builders::TableExt>::NewValues
{
    #[inline]
    fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
        use diesel::Column;
        if let (Some(installation_namespace_id), Some(installation_id)) = (
            <Self as diesel_builders::MayGetColumn<
                platform_audit_events::installation_namespace_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                platform_audit_events::installation_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        ) && (*installation_namespace_id).is_none() != (*installation_id).is_none()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::platform_audit_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::platform_audit_events::installation_namespace_id::NAME,
                        crate::platform_audit_events::installation_id::NAME,
                    ],
                    "(installation_namespace_id IS NULL) = (installation_id IS NULL)",
                ),
            );
        }
        if let (Some(operation), Some(old_row), Some(new_row)) = (
            <Self as diesel_builders::MayGetColumn<
                platform_audit_events::operation,
            >>::may_get_column_ref(self),
            <Self as diesel_builders::MayGetColumn<
                platform_audit_events::old_row,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                platform_audit_events::new_row,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        ) {
            if (*operation == ::aps_authz_audit_operation::AuditOperation::Insert)
                != old_row.as_ref().is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::platform_audit_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::platform_audit_events::operation::NAME,
                            crate::platform_audit_events::old_row::NAME,
                        ],
                        "(operation = 'INSERT'::authz.audit_operation) = (old_row IS NULL)",
                    ),
                );
            }
            if (*operation == ::aps_authz_audit_operation::AuditOperation::Delete)
                != new_row.as_ref().is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::platform_audit_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::platform_audit_events::operation::NAME,
                            crate::platform_audit_events::new_row::NAME,
                        ],
                        "(operation = 'DELETE'::authz.audit_operation) = (new_row IS NULL)",
                    ),
                );
            }
        }
        Ok(())
    }
}
