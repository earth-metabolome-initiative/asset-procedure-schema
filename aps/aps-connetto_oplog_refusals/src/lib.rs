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
/// Tables each major's server refused to follow.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(primary_key(major, table_name))]
#[diesel(table_name = connetto_oplog_refusals)]
pub struct ConnettoOplogRefusal {
    /// Schema major whose server refused the table.
    major: i64,
    /// Refused table.
    table_name: String,
}
impl ::diesel_builders::ValidateColumn<connetto_oplog_refusals::major>
    for <connetto_oplog_refusals::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(major: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if major <= &0i64 {
            return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                <crate::connetto_oplog_refusals::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_refusals::major::NAME,
                0f64,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<connetto_oplog_refusals::table_name>
    for <connetto_oplog_refusals::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(table_name: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if table_name.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::connetto_oplog_refusals::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_refusals::table_name::NAME,
            ));
        }
        if table_name.chars().count() > 127usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::connetto_oplog_refusals::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_refusals::table_name::NAME,
                127usize,
            ));
        }
        Ok(())
    }
}
impl ConnettoOplogRefusal {
    /// Returns the primary key of this row.
    #[inline]
    #[must_use]
    pub fn key(&self) -> ConnettoOplogRefusalKey {
        ConnettoOplogRefusalKey { major: self.major, table_name: self.table_name.clone() }
    }
}
/// The primary key of a row of `connetto_oplog_refusals`.
#[derive(
    Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
)]
pub struct ConnettoOplogRefusalKey {
    /// The `major` column of the key.
    pub major: i64,
    /// The `table_name` column of the key.
    pub table_name: String,
}
/// Sets the primary key of a `connetto_oplog_refusals` row from one key on its
/// builder.
pub trait SetConnettoOplogRefusalKey: Sized {
    /// Sets every column of the primary key from `key`.
    fn key_ref(&mut self, key: ConnettoOplogRefusalKey) -> &mut Self;
    /// Sets every column of the primary key from `key`.
    #[inline]
    #[must_use]
    fn key(mut self, key: ConnettoOplogRefusalKey) -> Self {
        self.key_ref(key);
        self
    }
}
impl<T> SetConnettoOplogRefusalKey for T
where
    T: ::diesel::associations::HasTable<Table = connetto_oplog_refusals::table>
        + ::diesel_builders::SetColumn<connetto_oplog_refusals::major>
        + ::diesel_builders::SetColumn<connetto_oplog_refusals::table_name>,
{
    #[inline]
    fn key_ref(&mut self, key: ConnettoOplogRefusalKey) -> &mut Self {
        ::diesel_builders::SetColumn::<connetto_oplog_refusals::major>::set_column(self, key.major);
        ::diesel_builders::SetColumn::<connetto_oplog_refusals::table_name>::set_column(
            self,
            key.table_name,
        );
        self
    }
}
/// Checks and sets the primary key of a `connetto_oplog_refusals` row from one
/// key on its builder.
pub trait TrySetConnettoOplogRefusalKey: Sized {
    /// Checks and sets every column of the primary key from `key`.
    ///
    /// # Errors
    ///
    /// Returns a validation error if a column or a propagated value is
    /// rejected.
    fn try_key_ref(
        &mut self,
        key: ConnettoOplogRefusalKey,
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
        key: ConnettoOplogRefusalKey,
    ) -> Result<Self, ::validation_errors::ValidationError> {
        self.try_key_ref(key)?;
        Ok(self)
    }
}
impl<T> TrySetConnettoOplogRefusalKey for T
where
    T: ::diesel::associations::HasTable<Table = connetto_oplog_refusals::table>
        + ::diesel_builders::TrySetColumn<connetto_oplog_refusals::major>
        + ::diesel_builders::TrySetColumn<connetto_oplog_refusals::table_name>,
    ::validation_errors::ValidationError:
        From<<T as ::diesel_builders::ValidateColumn<connetto_oplog_refusals::major>>::Error>,
    ::validation_errors::ValidationError:
        From<<T as ::diesel_builders::ValidateColumn<connetto_oplog_refusals::table_name>>::Error>,
{
    #[inline]
    fn try_key_ref(
        &mut self,
        key: ConnettoOplogRefusalKey,
    ) -> Result<&mut Self, ::validation_errors::ValidationError> {
        ::diesel_builders::TrySetColumn::<connetto_oplog_refusals::major>::try_set_column(
            self, key.major,
        )?;
        ::diesel_builders::TrySetColumn::<connetto_oplog_refusals::table_name>::try_set_column(
            self,
            key.table_name,
        )?;
        Ok(self)
    }
}
impl ::diesel::expression_methods::EqAll<ConnettoOplogRefusalKey>
    for (connetto_oplog_refusals::major, connetto_oplog_refusals::table_name)
{
    type Output = <(
        connetto_oplog_refusals::major,
        connetto_oplog_refusals::table_name,
    ) as ::diesel::expression_methods::EqAll<(i64, String)>>::Output;
    #[inline]
    fn eq_all(self, key: ConnettoOplogRefusalKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(self, (key.major, key.table_name))
    }
}
