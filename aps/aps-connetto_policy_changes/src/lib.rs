#[derive(
    Copy,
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
/// The marker a migration flips after changing policies, which every major's
/// publication carries to its server.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(primary_key(singleton))]
#[diesel(table_name = connetto_policy_changes)]
pub struct ConnettoPolicyChange {
    /// Constant `true` holding the table to one row.
    #[table_model(default = true)]
    singleton: bool,
    /// Flipped by every policy change, so each one publishes an update.
    #[table_model(database_default)]
    #[infallible]
    changed: bool,
}
impl ::diesel_builders::ValidateColumn<connetto_policy_changes::singleton>
    for <connetto_policy_changes::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(singleton: &bool) -> Result<(), Self::Error> {
        use diesel::Column;
        if !*singleton {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::connetto_policy_changes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::connetto_policy_changes::singleton::NAME],
                "singleton",
            ));
        }
        Ok(())
    }
}
