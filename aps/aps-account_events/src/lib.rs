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
    ::diesel_builders::prelude::TableModel,
)]
/// Account lifecycle and permission events recorded for auditing.
#[table_model(error = ::validation_errors::ValidationError)]
#[table_model(record_error = ::validation_errors::ValidationError)]
#[table_model(surrogate_key)]
#[diesel(table_name = account_events)]
pub struct AccountEvent {
    /// Database-generated account event identifier.
    id: i64,
    /// Event time, defaulting to the current transaction time.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    at: ::rosetta_utc::TimestampUTC,
    /// Account operation classified by the `authz.account_operation`
    /// enumeration.
    #[infallible]
    #[diesel(sql_type = ::aps_authz_account_operation::sql_types::AccountOperation)]
    operation: ::aps_authz_account_operation::AccountOperation,
    /// Login session associated with the event, if present.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    session_id: Option<::rosetta_uuid::Uuid>,
    /// User associated with the event, mutually exclusive with an app or
    /// installation.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    user_id: Option<::rosetta_uuid::Uuid>,
    /// Namespace of the app associated with the event.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    app_namespace_id: Option<::rosetta_uuid::Uuid>,
    /// Identifier of the app within its recorded namespace.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    app_id: Option<::rosetta_uuid::Uuid>,
    /// Namespace of the installation associated with the event.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    installation_namespace_id: Option<::rosetta_uuid::Uuid>,
    /// Identifier of the installation within its recorded namespace.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    installation_id: Option<::rosetta_uuid::Uuid>,
    /// Operator identifier supplied for the audited action, if present.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    operator_id: Option<::rosetta_uuid::Uuid>,
    /// Name of the affected table, required when a row identifier is recorded.
    #[table_model(database_default)]
    table_name: Option<String>,
    /// Namespace of the affected row, when the row has a namespace.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    row_namespace_id: Option<::rosetta_uuid::Uuid>,
    /// Identifier of the affected row in the named table.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    row_id: Option<::rosetta_uuid::Uuid>,
    /// Namespace of the subject associated with the event.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    subject_namespace_id: Option<::rosetta_uuid::Uuid>,
    /// Identifier of the subject within its recorded namespace.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    subject_id: Option<::rosetta_uuid::Uuid>,
    /// Login provider name attached to the event, if present.
    #[table_model(database_default)]
    provider: Option<String>,
    /// HTTPS login issuer address attached to the event, if present.
    #[table_model(database_default)]
    issuer: Option<String>,
    /// Why the event happened, a nonempty label of at most 255 characters, if
    /// present.
    #[table_model(database_default)]
    reason: Option<String>,
}
impl ::diesel_builders::ValidateColumn<account_events::table_name>
    for <account_events::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(table_name: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if table_name.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::account_events::table_name::NAME,
            ));
        }
        if table_name.chars().count() > 63usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::account_events::table_name::NAME,
                63usize,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<account_events::provider>
    for <account_events::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(provider: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if !({
            static PATTERN: ::std::sync::LazyLock<::regex::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regex::Regex::new("(?:\\A[a-z][0-9_a-z]{0,62}\\z)")
                        .expect("synql compiled the pattern when generating this crate")
                });
            PATTERN.is_match(provider.as_str())
        }) {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::account_events::provider::NAME],
                "provider ~ '^[a-z][a-z0-9_]{0,62}$'::TEXT",
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<account_events::issuer>
    for <account_events::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(issuer: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if !({
            let text = issuer.as_str();
            'like: {
                let mut rest = text.chars();
                if !(rest.next() == Some('h')
                    && rest.next() == Some('t')
                    && rest.next() == Some('t')
                    && rest.next() == Some('p')
                    && rest.next() == Some('s')
                    && rest.next() == Some(':')
                    && rest.next() == Some('/')
                    && rest.next() == Some('/'))
                {
                    break 'like false;
                }
                true
            }
        }) {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::account_events::issuer::NAME],
                "issuer ~~ 'https://%'::TEXT",
            ));
        }
        if issuer.chars().count() > 2048usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::account_events::issuer::NAME,
                2048usize,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<account_events::reason>
    for <account_events::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(reason: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if reason.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::account_events::reason::NAME,
            ));
        }
        if reason.chars().count() > 255usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::account_events::reason::NAME,
                255usize,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateRecord<account_events::table>
    for <account_events::table as ::diesel_builders::TableExt>::NewValues
{
    #[inline]
    fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
        use diesel::Column;
        if let (Some(app_namespace_id), Some(app_id)) = (
            <Self as diesel_builders::MayGetColumn<
                account_events::app_namespace_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                account_events::app_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        ) && (*app_namespace_id).is_none() != (*app_id).is_none()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::account_events::app_namespace_id::NAME,
                        crate::account_events::app_id::NAME,
                    ],
                    "(app_namespace_id IS NULL) = (app_id IS NULL)",
                ),
            );
        }
        if let (Some(installation_namespace_id), Some(installation_id)) = (
            <Self as diesel_builders::MayGetColumn<
                account_events::installation_namespace_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                account_events::installation_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        ) && (*installation_namespace_id).is_none() != (*installation_id).is_none()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::account_events::installation_namespace_id::NAME,
                        crate::account_events::installation_id::NAME,
                    ],
                    "(installation_namespace_id IS NULL) = (installation_id IS NULL)",
                ),
            );
        }
        if let (Some(user_id), Some(app_id)) = (
            <Self as diesel_builders::MayGetColumn<account_events::user_id>>::may_get_column_ref(
                self,
            )
            .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<account_events::app_id>>::may_get_column_ref(
                self,
            )
            .or(Some(&None)),
        ) && !((*user_id).is_none() || (*app_id).is_none())
        {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::account_events::user_id::NAME, crate::account_events::app_id::NAME],
                "(user_id IS NULL) OR (app_id IS NULL)",
            ));
        }
        if let (Some(user_id), Some(installation_id)) = (
            <Self as diesel_builders::MayGetColumn<
                account_events::user_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                account_events::installation_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        ) && !((*user_id).is_none() || (*installation_id).is_none())
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::account_events::user_id::NAME,
                        crate::account_events::installation_id::NAME,
                    ],
                    "(user_id IS NULL) OR (installation_id IS NULL)",
                ),
            );
        }
        if let (Some(app_id), Some(installation_id)) = (
            <Self as diesel_builders::MayGetColumn<
                account_events::app_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                account_events::installation_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        ) && !((*app_id).is_none() || (*installation_id).is_none())
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::account_events::app_id::NAME,
                        crate::account_events::installation_id::NAME,
                    ],
                    "(app_id IS NULL) OR (installation_id IS NULL)",
                ),
            );
        }
        if let (Some(row_namespace_id), Some(row_id)) = (
            <Self as diesel_builders::MayGetColumn<
                account_events::row_namespace_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                account_events::row_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        ) && !((*row_namespace_id).is_none() || (*row_id).is_some())
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::account_events::row_namespace_id::NAME,
                        crate::account_events::row_id::NAME,
                    ],
                    "(row_namespace_id IS NULL) OR (row_id IS NOT NULL)",
                ),
            );
        }
        if let (Some(subject_namespace_id), Some(subject_id)) = (
            <Self as diesel_builders::MayGetColumn<
                account_events::subject_namespace_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                account_events::subject_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        ) && (*subject_namespace_id).is_none() != (*subject_id).is_none()
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::account_events::subject_namespace_id::NAME,
                        crate::account_events::subject_id::NAME,
                    ],
                    "(subject_namespace_id IS NULL) = (subject_id IS NULL)",
                ),
            );
        }
        if let (Some(table_name), Some(row_id)) = (
            <Self as diesel_builders::MayGetColumn<
                account_events::table_name,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                account_events::row_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        ) && !((*row_id).is_none() || table_name.as_deref().is_some())
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::account_events::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::account_events::row_id::NAME,
                        crate::account_events::table_name::NAME,
                    ],
                    "(row_id IS NULL) OR (table_name IS NOT NULL)",
                ),
            );
        }
        Ok(())
    }
}
