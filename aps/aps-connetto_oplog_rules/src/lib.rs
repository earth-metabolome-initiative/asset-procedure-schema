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
/// Rule fingerprints each major's server followed, by table.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(primary_key(major, table_name))]
#[diesel(table_name = connetto_oplog_rules)]
pub struct ConnettoOplogRule {
    /// Schema major whose server followed the rules.
    major: i64,
    /// Table the rules govern.
    table_name: String,
    /// Fingerprint of the followed rules.
    fingerprint: String,
}
impl ::diesel_builders::ValidateColumn<connetto_oplog_rules::major>
    for <connetto_oplog_rules::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(major: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if major <= &0i64 {
            return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                <crate::connetto_oplog_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_rules::major::NAME,
                0f64,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<connetto_oplog_rules::table_name>
    for <connetto_oplog_rules::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(table_name: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if table_name.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::connetto_oplog_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_rules::table_name::NAME,
            ));
        }
        if table_name.chars().count() > 127usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::connetto_oplog_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_rules::table_name::NAME,
                127usize,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<connetto_oplog_rules::fingerprint>
    for <connetto_oplog_rules::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(fingerprint: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if fingerprint.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::connetto_oplog_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_rules::fingerprint::NAME,
            ));
        }
        if fingerprint.chars().count() > 256usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::connetto_oplog_rules::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_rules::fingerprint::NAME,
                256usize,
            ));
        }
        Ok(())
    }
}
impl ConnettoOplogRule {
    /// Returns the primary key of this row.
    #[inline]
    #[must_use]
    pub fn key(&self) -> ConnettoOplogRuleKey {
        ConnettoOplogRuleKey { major: self.major, table_name: self.table_name.clone() }
    }
}
/// The primary key of a row of `connetto_oplog_rules`.
#[derive(
    Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
)]
pub struct ConnettoOplogRuleKey {
    /// The `major` column of the key.
    pub major: i64,
    /// The `table_name` column of the key.
    pub table_name: String,
}
/// Sets the primary key of a `connetto_oplog_rules` row from one key on its
/// builder.
pub trait SetConnettoOplogRuleKey: Sized {
    /// Sets every column of the primary key from `key`.
    fn key_ref(&mut self, key: ConnettoOplogRuleKey) -> &mut Self;
    /// Sets every column of the primary key from `key`.
    #[inline]
    #[must_use]
    fn key(mut self, key: ConnettoOplogRuleKey) -> Self {
        self.key_ref(key);
        self
    }
}
impl<T> SetConnettoOplogRuleKey for T
where
    T: ::diesel::associations::HasTable<Table = connetto_oplog_rules::table>
        + ::diesel_builders::SetColumn<connetto_oplog_rules::major>
        + ::diesel_builders::SetColumn<connetto_oplog_rules::table_name>,
{
    #[inline]
    fn key_ref(&mut self, key: ConnettoOplogRuleKey) -> &mut Self {
        ::diesel_builders::SetColumn::<connetto_oplog_rules::major>::set_column(self, key.major);
        ::diesel_builders::SetColumn::<connetto_oplog_rules::table_name>::set_column(
            self,
            key.table_name,
        );
        self
    }
}
/// Checks and sets the primary key of a `connetto_oplog_rules` row from one key
/// on its builder.
pub trait TrySetConnettoOplogRuleKey: Sized {
    /// Checks and sets every column of the primary key from `key`.
    ///
    /// # Errors
    ///
    /// Returns a validation error if a column or a propagated value is
    /// rejected.
    fn try_key_ref(
        &mut self,
        key: ConnettoOplogRuleKey,
    ) -> Result<&mut Self, ::validation_errors::ValidationError>;
    /// Checks and sets every column of the primary key from `key`.
    ///
    /// # Errors
    ///
    /// Returns a validation error if a column or a propagated value is
    /// rejected.
    #[inline]
    fn try_key(
        mut self,
        key: ConnettoOplogRuleKey,
    ) -> Result<Self, ::validation_errors::ValidationError> {
        self.try_key_ref(key)?;
        Ok(self)
    }
}
impl<T> TrySetConnettoOplogRuleKey for T
where
    T: ::diesel::associations::HasTable<Table = connetto_oplog_rules::table>
        + ::diesel_builders::TrySetColumn<connetto_oplog_rules::major>
        + ::diesel_builders::TrySetColumn<connetto_oplog_rules::table_name>,
    ::validation_errors::ValidationError:
        From<<T as ::diesel_builders::ValidateColumn<connetto_oplog_rules::major>>::Error>,
    ::validation_errors::ValidationError:
        From<<T as ::diesel_builders::ValidateColumn<connetto_oplog_rules::table_name>>::Error>,
{
    #[inline]
    fn try_key_ref(
        &mut self,
        key: ConnettoOplogRuleKey,
    ) -> Result<&mut Self, ::validation_errors::ValidationError> {
        ::diesel_builders::TrySetColumn::<connetto_oplog_rules::major>::try_set_column(
            self, key.major,
        )?;
        ::diesel_builders::TrySetColumn::<connetto_oplog_rules::table_name>::try_set_column(
            self,
            key.table_name,
        )?;
        Ok(self)
    }
}
impl ::diesel::expression_methods::EqAll<ConnettoOplogRuleKey>
    for (connetto_oplog_rules::major, connetto_oplog_rules::table_name)
{
    type Output = <(
        connetto_oplog_rules::major,
        connetto_oplog_rules::table_name,
    ) as ::diesel::expression_methods::EqAll<(i64, String)>>::Output;
    #[inline]
    fn eq_all(self, key: ConnettoOplogRuleKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(self, (key.major, key.table_name))
    }
}
