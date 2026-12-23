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
/// Reconnect log of each schema major, partitioned by major.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(primary_key(major, commit_lsn, xid, ordinal))]
#[diesel(table_name = connetto_oplog_entries)]
pub struct ConnettoOplogEntry {
    /// Schema major whose server appended the entry.
    major: i64,
    /// Commit position of the entry's transaction.
    #[infallible]
    commit_lsn: i64,
    /// Transaction identifier of the entry.
    #[infallible]
    xid: i64,
    /// Position of the entry within its transaction.
    #[infallible]
    ordinal: i64,
    /// Table the entry changed.
    table_name: String,
    /// Change kind of the entry.
    #[infallible]
    #[diesel(sql_type = ::aps_public_connetto_change_op::sql_types::ConnettoChangeOp)]
    op: ::aps_public_connetto_change_op::ConnettoChangeOp,
    /// Encoded primary key of the changed row.
    #[infallible]
    pk: Vec<u8>,
    /// Whether the entry deletes its row.
    #[infallible]
    is_tombstone: bool,
    /// Encoded change event.
    #[infallible]
    event: Vec<u8>,
    /// Encoded row payload.
    #[infallible]
    payload: Vec<u8>,
    /// Append time, defaulting to the current transaction time.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    appended_at: ::rosetta_utc::TimestampUTC,
}
impl ::diesel_builders::ValidateColumn<connetto_oplog_entries::major>
    for <connetto_oplog_entries::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(major: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if major <= &0i64 {
            return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                <crate::connetto_oplog_entries::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_entries::major::NAME,
                0f64,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<connetto_oplog_entries::table_name>
    for <connetto_oplog_entries::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(table_name: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if table_name.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::connetto_oplog_entries::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_entries::table_name::NAME,
            ));
        }
        if table_name.chars().count() > 127usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::connetto_oplog_entries::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::connetto_oplog_entries::table_name::NAME,
                127usize,
            ));
        }
        Ok(())
    }
}
impl ConnettoOplogEntry {
    /// Returns the primary key of this row.
    #[inline]
    #[must_use]
    pub fn key(&self) -> ConnettoOplogEntryKey {
        ConnettoOplogEntryKey {
            major: self.major,
            commit_lsn: self.commit_lsn,
            xid: self.xid,
            ordinal: self.ordinal,
        }
    }
}
/// The primary key of a row of `connetto_oplog_entries`.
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
pub struct ConnettoOplogEntryKey {
    /// The `major` column of the key.
    pub major: i64,
    /// The `commit_lsn` column of the key.
    pub commit_lsn: i64,
    /// The `xid` column of the key.
    pub xid: i64,
    /// The `ordinal` column of the key.
    pub ordinal: i64,
}
/// Sets the primary key of a `connetto_oplog_entries` row from one key on its
/// builder.
pub trait SetConnettoOplogEntryKey: Sized {
    /// Sets every column of the primary key from `key`.
    fn key_ref(&mut self, key: ConnettoOplogEntryKey) -> &mut Self;
    /// Sets every column of the primary key from `key`.
    #[inline]
    #[must_use]
    fn key(mut self, key: ConnettoOplogEntryKey) -> Self {
        self.key_ref(key);
        self
    }
}
impl<T> SetConnettoOplogEntryKey for T
where
    T: ::diesel::associations::HasTable<Table = connetto_oplog_entries::table>
        + ::diesel_builders::SetColumn<connetto_oplog_entries::major>
        + ::diesel_builders::SetColumn<connetto_oplog_entries::commit_lsn>
        + ::diesel_builders::SetColumn<connetto_oplog_entries::xid>
        + ::diesel_builders::SetColumn<connetto_oplog_entries::ordinal>,
{
    #[inline]
    fn key_ref(&mut self, key: ConnettoOplogEntryKey) -> &mut Self {
        ::diesel_builders::SetColumn::<connetto_oplog_entries::major>::set_column(self, key.major);
        ::diesel_builders::SetColumn::<connetto_oplog_entries::commit_lsn>::set_column(
            self,
            key.commit_lsn,
        );
        ::diesel_builders::SetColumn::<connetto_oplog_entries::xid>::set_column(self, key.xid);
        ::diesel_builders::SetColumn::<connetto_oplog_entries::ordinal>::set_column(
            self,
            key.ordinal,
        );
        self
    }
}
/// Checks and sets the primary key of a `connetto_oplog_entries` row from one
/// key on its builder.
pub trait TrySetConnettoOplogEntryKey: Sized {
    /// Checks and sets every column of the primary key from `key`.
    ///
    /// # Errors
    ///
    /// Returns a validation error if a column or a propagated value is
    /// rejected.
    fn try_key_ref(
        &mut self,
        key: ConnettoOplogEntryKey,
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
        key: ConnettoOplogEntryKey,
    ) -> Result<Self, ::validation_errors::ValidationError> {
        self.try_key_ref(key)?;
        Ok(self)
    }
}
impl<T> TrySetConnettoOplogEntryKey for T
where
    T: ::diesel::associations::HasTable<Table = connetto_oplog_entries::table>
        + ::diesel_builders::TrySetColumn<connetto_oplog_entries::major>
        + ::diesel_builders::TrySetColumn<connetto_oplog_entries::commit_lsn>
        + ::diesel_builders::TrySetColumn<connetto_oplog_entries::xid>
        + ::diesel_builders::TrySetColumn<connetto_oplog_entries::ordinal>,
    ::validation_errors::ValidationError:
        From<<T as ::diesel_builders::ValidateColumn<connetto_oplog_entries::major>>::Error>,
    ::validation_errors::ValidationError:
        From<<T as ::diesel_builders::ValidateColumn<connetto_oplog_entries::commit_lsn>>::Error>,
    ::validation_errors::ValidationError:
        From<<T as ::diesel_builders::ValidateColumn<connetto_oplog_entries::xid>>::Error>,
    ::validation_errors::ValidationError:
        From<<T as ::diesel_builders::ValidateColumn<connetto_oplog_entries::ordinal>>::Error>,
{
    #[inline]
    fn try_key_ref(
        &mut self,
        key: ConnettoOplogEntryKey,
    ) -> Result<&mut Self, ::validation_errors::ValidationError> {
        ::diesel_builders::TrySetColumn::<connetto_oplog_entries::major>::try_set_column(
            self, key.major,
        )?;
        ::diesel_builders::TrySetColumn::<connetto_oplog_entries::commit_lsn>::try_set_column(
            self,
            key.commit_lsn,
        )?;
        ::diesel_builders::TrySetColumn::<connetto_oplog_entries::xid>::try_set_column(
            self, key.xid,
        )?;
        ::diesel_builders::TrySetColumn::<connetto_oplog_entries::ordinal>::try_set_column(
            self,
            key.ordinal,
        )?;
        Ok(self)
    }
}
impl ::diesel::expression_methods::EqAll<ConnettoOplogEntryKey>
    for (
        connetto_oplog_entries::major,
        connetto_oplog_entries::commit_lsn,
        connetto_oplog_entries::xid,
        connetto_oplog_entries::ordinal,
    )
{
    type Output = <(
        connetto_oplog_entries::major,
        connetto_oplog_entries::commit_lsn,
        connetto_oplog_entries::xid,
        connetto_oplog_entries::ordinal,
    ) as ::diesel::expression_methods::EqAll<(i64, i64, i64, i64)>>::Output;
    #[inline]
    fn eq_all(self, key: ConnettoOplogEntryKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(
            self,
            (key.major, key.commit_lsn, key.xid, key.ordinal),
        )
    }
}
