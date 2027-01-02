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
/// An opaque key standing for one share link or one installation in the
/// attachments it makes, readable by its principal and the file service.
#[table_model(error = ::validation_errors::ValidationError)]
#[table_model(record_error = ::validation_errors::ValidationError)]
#[diesel(table_name = connetto_file_principal_keys)]
pub struct ConnettoFilePrincipalKey {
    /// Key the server generates with the share link or installation.
    #[table_model(default = ::rosetta_uuid::Uuid::new_v4())]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    id: ::rosetta_uuid::Uuid,
    /// Namespace of the share link the key stands for.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    share_link_namespace_id: Option<::rosetta_uuid::Uuid>,
    /// Share link the key stands for, within its namespace.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    share_link_id: Option<::rosetta_uuid::Uuid>,
    /// Namespace of the installation the key stands for.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    installation_namespace_id: Option<::rosetta_uuid::Uuid>,
    /// Installation the key stands for, within its namespace.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    installation_id: Option<::rosetta_uuid::Uuid>,
}
::diesel_builders::prelude::unique_index!(
    connetto_file_principal_keys::share_link_namespace_id,
    connetto_file_principal_keys::share_link_id,
    connetto_file_principal_keys::installation_namespace_id,
    connetto_file_principal_keys::installation_id
);
impl ::diesel_builders::ValidateRecord<connetto_file_principal_keys::table>
    for <connetto_file_principal_keys::table as ::diesel_builders::TableExt>::NewValues
{
    #[inline]
    fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
        use diesel::Column;
        if let (Some(share_link_namespace_id), Some(share_link_id)) =
            (
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_principal_keys::share_link_namespace_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_principal_keys::share_link_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            )
            && (*share_link_namespace_id).is_none() != (*share_link_id).is_none()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_file_principal_keys::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_file_principal_keys::share_link_namespace_id::NAME,
                        crate::connetto_file_principal_keys::share_link_id::NAME,
                    ],
                    "(share_link_namespace_id IS NULL) = (share_link_id IS NULL)",
                ),
            );
        }
        if let (Some(installation_namespace_id), Some(installation_id)) = (
            <Self as diesel_builders::MayGetColumn<
                connetto_file_principal_keys::installation_namespace_id,
            >>::may_get_column_ref(self)
            .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                connetto_file_principal_keys::installation_id,
            >>::may_get_column_ref(self)
            .or(Some(&None)),
        ) && (*installation_namespace_id).is_none() != (*installation_id).is_none()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_file_principal_keys::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_file_principal_keys::installation_namespace_id::NAME,
                        crate::connetto_file_principal_keys::installation_id::NAME,
                    ],
                    "(installation_namespace_id IS NULL) = (installation_id IS NULL)",
                ),
            );
        }
        if let (Some(share_link_id), Some(installation_id)) =
            (
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_principal_keys::share_link_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
                <Self as diesel_builders::MayGetColumn<
                    connetto_file_principal_keys::installation_id,
                >>::may_get_column_ref(self)
                .or(Some(&None)),
            )
            && (*share_link_id).is_none() == (*installation_id).is_none()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::connetto_file_principal_keys::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::connetto_file_principal_keys::share_link_id::NAME,
                        crate::connetto_file_principal_keys::installation_id::NAME,
                    ],
                    "(share_link_id IS NULL) <> (installation_id IS NULL)",
                ),
            );
        }
        Ok(())
    }
}
