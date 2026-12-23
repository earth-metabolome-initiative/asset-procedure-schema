#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_connetto_durable_instances;
pub mod connetto_durable_failures_model {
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
    /// Failure that ended a waking query's wake guarantee.
    #[table_model(ancestors(aps_connetto_durable_instances::connetto_durable_instances))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(major, instance))]
    #[table_model(
        foreign_key(
            (major, instance),
            (
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
                ::aps_connetto_durable_instances::connetto_durable_instances::instance
            )
        )
    )]
    #[diesel(table_name = connetto_durable_failures)]
    pub struct ConnettoDurableFailure {
        /// Schema major whose engine recorded the failure.
        major: i64,
        /// Engine instance identifier.
        #[infallible]
        instance: i64,
        /// Commit position of the failing transaction.
        #[infallible]
        at_lsn: i64,
        /// Transaction identifier of the failing transaction.
        #[infallible]
        at_xid: i64,
        /// Commit position of the last boundary the query answered exactly.
        #[infallible]
        last_valid_lsn: i64,
        /// Transaction identifier of the last boundary the query answered
        /// exactly.
        #[infallible]
        last_valid_xid: i64,
        /// Encoded failure cause.
        #[infallible]
        #[diesel(sql_type = ::diesel::sql_types::Jsonb)]
        cause: ::serde_json::Value,
    }
    impl ::diesel_builders::ValidateColumn<connetto_durable_failures::major>
        for <connetto_durable_failures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(major: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if major <= &0i64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::connetto_durable_failures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_durable_failures::major::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_connetto_durable_instances::connetto_durable_instances::major,
        > for ConnettoDurableFailure
    {
        fn get_column_ref(
            &self,
        ) -> &<connetto_durable_failures::major as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.major
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_connetto_durable_instances::connetto_durable_instances::instance,
        > for ConnettoDurableFailure
    {
        fn get_column_ref(
            &self,
        ) -> &<connetto_durable_failures::instance as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.instance
        }
    }
    impl ConnettoDurableFailure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ConnettoDurableFailureKey {
            ConnettoDurableFailureKey { major: self.major, instance: self.instance }
        }
    }
    /// The primary key of a row of `connetto_durable_failures`.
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
    pub struct ConnettoDurableFailureKey {
        /// The `major` column of the key.
        pub major: i64,
        /// The `instance` column of the key.
        pub instance: i64,
    }
    /// Sets the primary key of a `connetto_durable_failures` row from one key
    /// on its builder.
    pub trait SetConnettoDurableFailureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ConnettoDurableFailureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ConnettoDurableFailureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetConnettoDurableFailureKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_durable_failures::table>
            + ::diesel_builders::SetColumn<connetto_durable_failures::major>
            + ::diesel_builders::SetColumn<connetto_durable_failures::instance>
            + ::diesel_builders::SetColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            > + ::diesel_builders::SetColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >,
    {
        #[inline]
        fn key_ref(&mut self, key: ConnettoDurableFailureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<connetto_durable_failures::major>::set_column(
                self, key.major,
            );
            ::diesel_builders::SetColumn::<connetto_durable_failures::instance>::set_column(
                self,
                key.instance,
            );
            ::diesel_builders::SetColumn::<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            >::set_column(self, key.major);
            ::diesel_builders::SetColumn::<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >::set_column(self, key.instance);
            self
        }
    }
    /// Checks and sets the primary key of a `connetto_durable_failures` row
    /// from one key on its builder.
    pub trait TrySetConnettoDurableFailureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ConnettoDurableFailureKey,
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
            key: ConnettoDurableFailureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetConnettoDurableFailureKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_durable_failures::table>
            + ::diesel_builders::TrySetColumn<connetto_durable_failures::major>
            + ::diesel_builders::TrySetColumn<connetto_durable_failures::instance>
            + ::diesel_builders::TrySetColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            > + ::diesel_builders::TrySetColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<connetto_durable_failures::major>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<connetto_durable_failures::instance>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ConnettoDurableFailureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<connetto_durable_failures::major>::try_set_column(
                self, key.major,
            )?;
            ::diesel_builders::TrySetColumn::<connetto_durable_failures::instance>::try_set_column(
                self,
                key.instance,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            >::try_set_column(self, key.major)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >::try_set_column(self, key.instance)?;
            Ok(self)
        }
    }
    impl From<ConnettoDurableFailureKey>
        for ::aps_connetto_durable_instances::ConnettoDurableInstanceKey
    {
        #[inline]
        fn from(key: ConnettoDurableFailureKey) -> Self {
            Self { major: key.major, instance: key.instance }
        }
    }
    impl ::diesel::expression_methods::EqAll<ConnettoDurableFailureKey>
        for (connetto_durable_failures::major, connetto_durable_failures::instance)
    {
        type Output = <(
            connetto_durable_failures::major,
            connetto_durable_failures::instance,
        ) as ::diesel::expression_methods::EqAll<(i64, i64)>>::Output;
        #[inline]
        fn eq_all(self, key: ConnettoDurableFailureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.major, key.instance))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        connetto_durable_failures,
        ::aps_connetto_durable_instances::connetto_durable_instances
    );
}
pub use connetto_durable_failures_model::*;
pub mod connetto_durable_instances_model {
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
    /// Waking queries each major's engine admitted, live or retired.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(major, instance))]
    #[diesel(table_name = connetto_durable_instances)]
    pub struct ConnettoDurableInstance {
        /// Schema major whose engine admitted the query.
        major: i64,
        /// Engine instance identifier.
        #[infallible]
        instance: i64,
        /// Session that registered the query.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        owner: ::rosetta_uuid::Uuid,
        /// Declared name of the query.
        name: String,
        /// Declared SQL of the query.
        query: String,
        /// Declared bind values of the query.
        #[infallible]
        #[diesel(sql_type = ::diesel::sql_types::Jsonb)]
        binds: ::serde_json::Value,
        /// Declared alert of the query.
        #[infallible]
        #[diesel(sql_type = ::diesel::sql_types::Jsonb)]
        alert: ::serde_json::Value,
        /// Tables the query reads under its owner's policies.
        #[infallible]
        tables: Vec<String>,
        /// Admission time, defaulting to the current transaction time.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        registered_at: ::rosetta_utc::TimestampUTC,
    }
    impl ::diesel_builders::ValidateColumn<connetto_durable_instances::major>
        for <connetto_durable_instances::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(major: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if major <= &0i64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::connetto_durable_instances::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_durable_instances::major::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_durable_instances::name>
        for <connetto_durable_instances::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::connetto_durable_instances::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_durable_instances::name::NAME,
                    ),
                );
            }
            if name.chars().count() > 256usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::connetto_durable_instances::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_durable_instances::name::NAME,
                        256usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<connetto_durable_instances::query>
        for <connetto_durable_instances::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(query: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if query.is_empty() {
                return Err(
                    ::validation_errors::ValidationError::empty(
                        <crate::connetto_durable_instances::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_durable_instances::query::NAME,
                    ),
                );
            }
            if query.chars().count() > 65536usize {
                return Err(
                    ::validation_errors::ValidationError::exceeds_max_length(
                        <crate::connetto_durable_instances::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_durable_instances::query::NAME,
                        65536usize,
                    ),
                );
            }
            Ok(())
        }
    }
    impl ConnettoDurableInstance {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ConnettoDurableInstanceKey {
            ConnettoDurableInstanceKey { major: self.major, instance: self.instance }
        }
    }
    /// The primary key of a row of `connetto_durable_instances`.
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
    pub struct ConnettoDurableInstanceKey {
        /// The `major` column of the key.
        pub major: i64,
        /// The `instance` column of the key.
        pub instance: i64,
    }
    /// Sets the primary key of a `connetto_durable_instances` row from one key
    /// on its builder.
    pub trait SetConnettoDurableInstanceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ConnettoDurableInstanceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ConnettoDurableInstanceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetConnettoDurableInstanceKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_durable_instances::table>
            + ::diesel_builders::SetColumn<connetto_durable_instances::major>
            + ::diesel_builders::SetColumn<connetto_durable_instances::instance>,
    {
        #[inline]
        fn key_ref(&mut self, key: ConnettoDurableInstanceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<connetto_durable_instances::major>::set_column(
                self, key.major,
            );
            ::diesel_builders::SetColumn::<connetto_durable_instances::instance>::set_column(
                self,
                key.instance,
            );
            self
        }
    }
    /// Checks and sets the primary key of a `connetto_durable_instances` row
    /// from one key on its builder.
    pub trait TrySetConnettoDurableInstanceKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ConnettoDurableInstanceKey,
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
            key: ConnettoDurableInstanceKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetConnettoDurableInstanceKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_durable_instances::table>
            + ::diesel_builders::TrySetColumn<connetto_durable_instances::major>
            + ::diesel_builders::TrySetColumn<connetto_durable_instances::instance>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<connetto_durable_instances::major>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<connetto_durable_instances::instance>>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ConnettoDurableInstanceKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<connetto_durable_instances::major>::try_set_column(
                self, key.major,
            )?;
            ::diesel_builders::TrySetColumn::<
                connetto_durable_instances::instance,
            >::try_set_column(self, key.instance)?;
            Ok(self)
        }
    }
    impl ::diesel::expression_methods::EqAll<ConnettoDurableInstanceKey>
        for (connetto_durable_instances::major, connetto_durable_instances::instance)
    {
        type Output = <(
            connetto_durable_instances::major,
            connetto_durable_instances::instance,
        ) as ::diesel::expression_methods::EqAll<(i64, i64)>>::Output;
        #[inline]
        fn eq_all(self, key: ConnettoDurableInstanceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.major, key.instance))
        }
    }
}
pub use connetto_durable_instances_model::*;
pub mod connetto_durable_retirements_model {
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
    /// Retirement of an admitted waking query.
    #[table_model(ancestors(aps_connetto_durable_instances::connetto_durable_instances))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(major, instance))]
    #[table_model(
        foreign_key(
            (major, instance),
            (
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
                ::aps_connetto_durable_instances::connetto_durable_instances::instance
            )
        )
    )]
    #[diesel(table_name = connetto_durable_retirements)]
    pub struct ConnettoDurableRetirement {
        /// Schema major whose engine retired the query.
        major: i64,
        /// Engine instance identifier.
        #[infallible]
        instance: i64,
        /// Retirement time stamped by the database.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        retired_at: ::rosetta_utc::TimestampUTC,
        /// Cause that retired the query.
        #[infallible]
        #[diesel(
            sql_type = ::aps_public_connetto_retirement_cause::sql_types::ConnettoRetirementCause
        )]
        cause: ::aps_public_connetto_retirement_cause::ConnettoRetirementCause,
    }
    impl ::diesel_builders::ValidateColumn<connetto_durable_retirements::major>
        for <connetto_durable_retirements::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(major: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if major <= &0i64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::connetto_durable_retirements::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_durable_retirements::major::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_connetto_durable_instances::connetto_durable_instances::major,
        > for ConnettoDurableRetirement
    {
        fn get_column_ref(
            &self,
        ) -> &<connetto_durable_retirements::major as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.major
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_connetto_durable_instances::connetto_durable_instances::instance,
        > for ConnettoDurableRetirement
    {
        fn get_column_ref(
            &self,
        ) -> &<connetto_durable_retirements::instance as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.instance
        }
    }
    impl ConnettoDurableRetirement {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ConnettoDurableRetirementKey {
            ConnettoDurableRetirementKey { major: self.major, instance: self.instance }
        }
    }
    /// The primary key of a row of `connetto_durable_retirements`.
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
    pub struct ConnettoDurableRetirementKey {
        /// The `major` column of the key.
        pub major: i64,
        /// The `instance` column of the key.
        pub instance: i64,
    }
    /// Sets the primary key of a `connetto_durable_retirements` row from one
    /// key on its builder.
    pub trait SetConnettoDurableRetirementKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ConnettoDurableRetirementKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ConnettoDurableRetirementKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetConnettoDurableRetirementKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_durable_retirements::table>
            + ::diesel_builders::SetColumn<connetto_durable_retirements::major>
            + ::diesel_builders::SetColumn<connetto_durable_retirements::instance>
            + ::diesel_builders::SetColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            > + ::diesel_builders::SetColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >,
    {
        #[inline]
        fn key_ref(&mut self, key: ConnettoDurableRetirementKey) -> &mut Self {
            ::diesel_builders::SetColumn::<connetto_durable_retirements::major>::set_column(
                self, key.major,
            );
            ::diesel_builders::SetColumn::<connetto_durable_retirements::instance>::set_column(
                self,
                key.instance,
            );
            ::diesel_builders::SetColumn::<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            >::set_column(self, key.major);
            ::diesel_builders::SetColumn::<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >::set_column(self, key.instance);
            self
        }
    }
    /// Checks and sets the primary key of a `connetto_durable_retirements` row
    /// from one key on its builder.
    pub trait TrySetConnettoDurableRetirementKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ConnettoDurableRetirementKey,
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
            key: ConnettoDurableRetirementKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetConnettoDurableRetirementKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_durable_retirements::table>
            + ::diesel_builders::TrySetColumn<connetto_durable_retirements::major>
            + ::diesel_builders::TrySetColumn<connetto_durable_retirements::instance>
            + ::diesel_builders::TrySetColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            > + ::diesel_builders::TrySetColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<connetto_durable_retirements::major>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<connetto_durable_retirements::instance>>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ConnettoDurableRetirementKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<connetto_durable_retirements::major>::try_set_column(
                self, key.major,
            )?;
            ::diesel_builders::TrySetColumn::<
                connetto_durable_retirements::instance,
            >::try_set_column(self, key.instance)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            >::try_set_column(self, key.major)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >::try_set_column(self, key.instance)?;
            Ok(self)
        }
    }
    impl From<ConnettoDurableRetirementKey>
        for ::aps_connetto_durable_instances::ConnettoDurableInstanceKey
    {
        #[inline]
        fn from(key: ConnettoDurableRetirementKey) -> Self {
            Self { major: key.major, instance: key.instance }
        }
    }
    impl ::diesel::expression_methods::EqAll<ConnettoDurableRetirementKey>
        for (connetto_durable_retirements::major, connetto_durable_retirements::instance)
    {
        type Output = <(
            connetto_durable_retirements::major,
            connetto_durable_retirements::instance,
        ) as ::diesel::expression_methods::EqAll<(i64, i64)>>::Output;
        #[inline]
        fn eq_all(self, key: ConnettoDurableRetirementKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.major, key.instance))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        connetto_durable_retirements,
        ::aps_connetto_durable_instances::connetto_durable_instances
    );
}
pub use connetto_durable_retirements_model::*;
pub mod connetto_durable_unread_changes_model {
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
    /// Newest unacknowledged answer change of each live waking query.
    #[table_model(ancestors(aps_connetto_durable_instances::connetto_durable_instances))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(major, instance))]
    #[table_model(
        foreign_key(
            (major, instance),
            (
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
                ::aps_connetto_durable_instances::connetto_durable_instances::instance
            )
        )
    )]
    #[diesel(table_name = connetto_durable_unread_changes)]
    pub struct ConnettoDurableUnreadChange {
        /// Schema major whose engine recorded the change.
        major: i64,
        /// Engine instance identifier.
        #[infallible]
        instance: i64,
        /// Commit position of the change.
        #[infallible]
        commit_lsn: i64,
        /// Transaction identifier of the change.
        #[infallible]
        xid: i64,
    }
    impl ::diesel_builders::ValidateColumn<connetto_durable_unread_changes::major>
        for <connetto_durable_unread_changes::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(major: &i64) -> Result<(), Self::Error> {
            use diesel::Column;
            if major <= &0i64 {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::connetto_durable_unread_changes::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::connetto_durable_unread_changes::major::NAME,
                        0f64,
                    ),
                );
            }
            Ok(())
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_connetto_durable_instances::connetto_durable_instances::major,
        > for ConnettoDurableUnreadChange
    {
        fn get_column_ref(
            &self,
        ) -> &<connetto_durable_unread_changes::major as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.major
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_connetto_durable_instances::connetto_durable_instances::instance,
        > for ConnettoDurableUnreadChange
    {
        fn get_column_ref(
            &self,
        ) -> &<connetto_durable_unread_changes::instance as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.instance
        }
    }
    impl ConnettoDurableUnreadChange {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ConnettoDurableUnreadChangeKey {
            ConnettoDurableUnreadChangeKey { major: self.major, instance: self.instance }
        }
    }
    /// The primary key of a row of `connetto_durable_unread_changes`.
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
    pub struct ConnettoDurableUnreadChangeKey {
        /// The `major` column of the key.
        pub major: i64,
        /// The `instance` column of the key.
        pub instance: i64,
    }
    /// Sets the primary key of a `connetto_durable_unread_changes` row from one
    /// key on its builder.
    pub trait SetConnettoDurableUnreadChangeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ConnettoDurableUnreadChangeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ConnettoDurableUnreadChangeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetConnettoDurableUnreadChangeKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_durable_unread_changes::table>
            + ::diesel_builders::SetColumn<connetto_durable_unread_changes::major>
            + ::diesel_builders::SetColumn<connetto_durable_unread_changes::instance>
            + ::diesel_builders::SetColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            > + ::diesel_builders::SetColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >,
    {
        #[inline]
        fn key_ref(&mut self, key: ConnettoDurableUnreadChangeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<connetto_durable_unread_changes::major>::set_column(
                self, key.major,
            );
            ::diesel_builders::SetColumn::<connetto_durable_unread_changes::instance>::set_column(
                self,
                key.instance,
            );
            ::diesel_builders::SetColumn::<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            >::set_column(self, key.major);
            ::diesel_builders::SetColumn::<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >::set_column(self, key.instance);
            self
        }
    }
    /// Checks and sets the primary key of a `connetto_durable_unread_changes`
    /// row from one key on its builder.
    pub trait TrySetConnettoDurableUnreadChangeKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: ConnettoDurableUnreadChangeKey,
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
            key: ConnettoDurableUnreadChangeKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetConnettoDurableUnreadChangeKey for T
    where
        T: ::diesel::associations::HasTable<Table = connetto_durable_unread_changes::table>
            + ::diesel_builders::TrySetColumn<connetto_durable_unread_changes::major>
            + ::diesel_builders::TrySetColumn<connetto_durable_unread_changes::instance>
            + ::diesel_builders::TrySetColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            > + ::diesel_builders::TrySetColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<connetto_durable_unread_changes::major>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    connetto_durable_unread_changes::instance,
                >>::Error,
            >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >>::Error,
        >,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: ConnettoDurableUnreadChangeKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                connetto_durable_unread_changes::major,
            >::try_set_column(self, key.major)?;
            ::diesel_builders::TrySetColumn::<
                connetto_durable_unread_changes::instance,
            >::try_set_column(self, key.instance)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_connetto_durable_instances::connetto_durable_instances::major,
            >::try_set_column(self, key.major)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_connetto_durable_instances::connetto_durable_instances::instance,
            >::try_set_column(self, key.instance)?;
            Ok(self)
        }
    }
    impl From<ConnettoDurableUnreadChangeKey>
        for ::aps_connetto_durable_instances::ConnettoDurableInstanceKey
    {
        #[inline]
        fn from(key: ConnettoDurableUnreadChangeKey) -> Self {
            Self { major: key.major, instance: key.instance }
        }
    }
    impl ::diesel::expression_methods::EqAll<ConnettoDurableUnreadChangeKey>
        for (connetto_durable_unread_changes::major, connetto_durable_unread_changes::instance)
    {
        type Output = <(
            connetto_durable_unread_changes::major,
            connetto_durable_unread_changes::instance,
        ) as ::diesel::expression_methods::EqAll<(i64, i64)>>::Output;
        #[inline]
        fn eq_all(self, key: ConnettoDurableUnreadChangeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.major, key.instance))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        connetto_durable_unread_changes,
        ::aps_connetto_durable_instances::connetto_durable_instances
    );
}
pub use connetto_durable_unread_changes_model::*;
