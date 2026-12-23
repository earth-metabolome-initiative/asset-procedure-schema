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
/// Commit positions of recorded transactions, by major.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(primary_key(major, xid))]
#[diesel(table_name = connetto_oplog_xids)]
pub struct ConnettoOplogXid {
    /// Schema major whose transaction is indexed.
    major: i64,
    /// Transaction identifier.
    #[infallible]
    xid: i64,
    /// Commit position of the transaction.
    #[infallible]
    commit_lsn: i64,
}
impl ::diesel_builders::ValidateColumn<connetto_oplog_xids::major>
    for <connetto_oplog_xids::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(major: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if major <= &0i64 {
            return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                <crate::connetto_oplog_xids::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_xids::major::NAME,
                0f64,
            ));
        }
        Ok(())
    }
}
impl ConnettoOplogXid {
    /// Returns the primary key of this row.
    #[inline]
    #[must_use]
    pub fn key(&self) -> ConnettoOplogXidKey {
        ConnettoOplogXidKey { major: self.major, xid: self.xid }
    }
}
/// The primary key of a row of `connetto_oplog_xids`.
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
pub struct ConnettoOplogXidKey {
    /// The `major` column of the key.
    pub major: i64,
    /// The `xid` column of the key.
    pub xid: i64,
}
/// Sets the primary key of a `connetto_oplog_xids` row from one key on its
/// builder.
pub trait SetConnettoOplogXidKey: Sized {
    /// Sets every column of the primary key from `key`.
    fn key_ref(&mut self, key: ConnettoOplogXidKey) -> &mut Self;
    /// Sets every column of the primary key from `key`.
    #[inline]
    #[must_use]
    fn key(mut self, key: ConnettoOplogXidKey) -> Self {
        self.key_ref(key);
        self
    }
}
impl<T> SetConnettoOplogXidKey for T
where
    T: ::diesel::associations::HasTable<Table = connetto_oplog_xids::table>
        + ::diesel_builders::SetColumn<connetto_oplog_xids::major>
        + ::diesel_builders::SetColumn<connetto_oplog_xids::xid>,
{
    #[inline]
    fn key_ref(&mut self, key: ConnettoOplogXidKey) -> &mut Self {
        ::diesel_builders::SetColumn::<connetto_oplog_xids::major>::set_column(self, key.major);
        ::diesel_builders::SetColumn::<connetto_oplog_xids::xid>::set_column(self, key.xid);
        self
    }
}
/// Checks and sets the primary key of a `connetto_oplog_xids` row from one key
/// on its builder.
pub trait TrySetConnettoOplogXidKey: Sized {
    /// Checks and sets every column of the primary key from `key`.
    ///
    /// # Errors
    ///
    /// Returns a validation error if a column or a propagated value is
    /// rejected.
    fn try_key_ref(
        &mut self,
        key: ConnettoOplogXidKey,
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
        key: ConnettoOplogXidKey,
    ) -> Result<Self, ::validation_errors::ValidationError> {
        self.try_key_ref(key)?;
        Ok(self)
    }
}
impl<T> TrySetConnettoOplogXidKey for T
where
    T: ::diesel::associations::HasTable<Table = connetto_oplog_xids::table>
        + ::diesel_builders::TrySetColumn<connetto_oplog_xids::major>
        + ::diesel_builders::TrySetColumn<connetto_oplog_xids::xid>,
    ::validation_errors::ValidationError:
        From<<T as ::diesel_builders::ValidateColumn<connetto_oplog_xids::major>>::Error>,
    ::validation_errors::ValidationError:
        From<<T as ::diesel_builders::ValidateColumn<connetto_oplog_xids::xid>>::Error>,
{
    #[inline]
    fn try_key_ref(
        &mut self,
        key: ConnettoOplogXidKey,
    ) -> Result<&mut Self, ::validation_errors::ValidationError> {
        ::diesel_builders::TrySetColumn::<connetto_oplog_xids::major>::try_set_column(
            self, key.major,
        )?;
        ::diesel_builders::TrySetColumn::<connetto_oplog_xids::xid>::try_set_column(self, key.xid)?;
        Ok(self)
    }
}
impl ::diesel::expression_methods::EqAll<ConnettoOplogXidKey>
    for (connetto_oplog_xids::major, connetto_oplog_xids::xid)
{
    type Output = <(
        connetto_oplog_xids::major,
        connetto_oplog_xids::xid,
    ) as ::diesel::expression_methods::EqAll<(i64, i64)>>::Output;
    #[inline]
    fn eq_all(self, key: ConnettoOplogXidKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(self, (key.major, key.xid))
    }
}
