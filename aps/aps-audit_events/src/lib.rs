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
/// No foreign keys, so the record outlives the rows, principals and
/// organizations it names.
#[table_model(error = ::validation_errors::ValidationError)]
#[table_model(record_error = ::validation_errors::ValidationError)]
#[table_model(surrogate_key)]
#[diesel(table_name = audit_events)]
pub struct AuditEvent {
    /// Database-generated identifier for the organization audit event.
    id: i64,
    /// Time at which the audited change occurred.
    #[infallible]
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    at: ::rosetta_utc::TimestampUTC,
    /// Namespace of the organization associated with the change.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    organization_namespace_id: ::rosetta_uuid::Uuid,
    /// Identifier of the organization associated with the change.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    organization_id: ::rosetta_uuid::Uuid,
    /// User identity associated with the change, when present.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    actor_id: Option<::rosetta_uuid::Uuid>,
    /// Namespace of the acting installation, when present.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    installation_namespace_id: Option<::rosetta_uuid::Uuid>,
    /// Identifier of the acting installation, when present.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    installation_id: Option<::rosetta_uuid::Uuid>,
    /// Namespace of the resource the change concerns, absent when it concerns
    /// none.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    resource_namespace_id: Option<::rosetta_uuid::Uuid>,
    /// Identifier of the resource the change concerns, absent when it concerns
    /// none.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    resource_id: Option<::rosetta_uuid::Uuid>,
    /// Category of the resource the change concerns, absent when it concerns
    /// none.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
    resource_kind: Option<::aps_authz_resource_kind::ResourceKind>,
    /// Name of the changed table, limited to 63 characters.
    table_name: String,
    /// Recorded operation, one of `INSERT`, `UPDATE` or `DELETE`.
    #[infallible]
    #[diesel(sql_type = ::aps_authz_audit_operation::sql_types::AuditOperation)]
    operation: ::aps_authz_audit_operation::AuditOperation,
    /// Row contents before the change, absent for an `INSERT`.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::diesel::sql_types::Jsonb)]
    old_row: Option<::serde_json::Value>,
    /// Row contents after the change, absent for a `DELETE`.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::diesel::sql_types::Jsonb)]
    new_row: Option<::serde_json::Value>,
}
impl ::diesel_builders::ValidateColumn<audit_events::table_name>
    for <audit_events::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(table_name: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if table_name.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::audit_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::audit_events::table_name::NAME,
            ));
        }
        if table_name.chars().count() > 63usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::audit_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::audit_events::table_name::NAME,
                63usize,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateRecord<audit_events::table>
    for <audit_events::table as ::diesel_builders::TableExt>::NewValues
{
    #[inline]
    fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
        use diesel::Column;
        if let (Some(installation_namespace_id), Some(installation_id)) = (
            <Self as diesel_builders::MayGetColumn<
                audit_events::installation_namespace_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                audit_events::installation_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        ) && (*installation_namespace_id).is_none() != (*installation_id).is_none()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::audit_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::audit_events::installation_namespace_id::NAME,
                        crate::audit_events::installation_id::NAME,
                    ],
                    "(installation_namespace_id IS NULL) = (installation_id IS NULL)",
                ),
            );
        }
        if let (Some(resource_namespace_id), Some(resource_id), Some(resource_kind)) = (
            <Self as diesel_builders::MayGetColumn<
                audit_events::resource_namespace_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                audit_events::resource_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                audit_events::resource_kind,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        ) {
            if (*resource_namespace_id).is_none() != (*resource_id).is_none() {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::audit_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::audit_events::resource_namespace_id::NAME,
                            crate::audit_events::resource_id::NAME,
                        ],
                        "(resource_namespace_id IS NULL) = (resource_id IS NULL)",
                    ),
                );
            }
            if (*resource_id).is_none() != (*resource_kind).is_none() {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::audit_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::audit_events::resource_id::NAME,
                            crate::audit_events::resource_kind::NAME,
                        ],
                        "(resource_id IS NULL) = (resource_kind IS NULL)",
                    ),
                );
            }
        }
        if let (Some(operation), Some(old_row), Some(new_row)) = (
            <Self as diesel_builders::MayGetColumn<audit_events::operation>>::may_get_column_ref(
                self,
            ),
            <Self as diesel_builders::MayGetColumn<audit_events::old_row>>::may_get_column_ref(
                self,
            )
            .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<audit_events::new_row>>::may_get_column_ref(
                self,
            )
            .or(Some(&None)),
        ) {
            if (*operation == ::aps_authz_audit_operation::AuditOperation::Insert)
                != old_row.as_ref().is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::audit_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::audit_events::operation::NAME, crate::audit_events::old_row::NAME],
                    "(operation = 'INSERT'::authz.audit_operation) = (old_row IS NULL)",
                ));
            }
            if (*operation == ::aps_authz_audit_operation::AuditOperation::Delete)
                != new_row.as_ref().is_none()
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::audit_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::audit_events::operation::NAME, crate::audit_events::new_row::NAME],
                    "(operation = 'DELETE'::authz.audit_operation) = (new_row IS NULL)",
                ));
            }
        }
        Ok(())
    }
}
