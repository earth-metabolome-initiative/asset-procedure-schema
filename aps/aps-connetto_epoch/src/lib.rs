#[derive(
    Clone,
    Default,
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
/// The PostgreSQL cluster a connetto server last confirmed after the restore
/// actions it requires.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(primary_key(singleton))]
#[diesel(table_name = connetto_epoch)]
pub struct ConnettoEpoch {
    /// Constant `true` holding the table to one row.
    #[table_model(default = true)]
    singleton: bool,
    /// Decimal `system_identifier` of the confirmed cluster.
    system_identifier: String,
}
impl ::diesel_builders::ValidateColumn<connetto_epoch::singleton>
    for <connetto_epoch::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(singleton: &bool) -> Result<(), Self::Error> {
        use diesel::Column;
        if !*singleton {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::connetto_epoch::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::connetto_epoch::singleton::NAME],
                "singleton",
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<connetto_epoch::system_identifier>
    for <connetto_epoch::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(system_identifier: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if !({
            static PATTERN: ::std::sync::LazyLock<::regex::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regex::Regex::new("(?:\\A[0-9]{1,20}\\z)")
                        .expect("synql compiled the pattern when generating this crate")
                });
            PATTERN.is_match(system_identifier.as_str())
        }) {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::connetto_epoch::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::connetto_epoch::system_identifier::NAME],
                "system_identifier ~ '^[0-9]{1,20}$'::TEXT",
            ));
        }
        Ok(())
    }
}
