//! Values and errors of the generated `TypedRows` trait of the `aps` crate,
//! so a runner writes and reads the rows of any typed procedure, template or
//! asset table it knows only by `table_name_id`.

use std::convert::Infallible;

use diesel_builders::{BuilderError, EitherValidationError, IncompleteBuilderError};
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;
use sqlitegis::diesel::GeographyValue;
use validation_errors::ValidationError;

use crate::shape::SqlType;

/// A value of a shaped column, one variant for each [`SqlType`].
#[derive(Debug, Clone, PartialEq)]
pub enum ColumnValue {
    /// A `DOUBLE PRECISION` value.
    DoublePrecision(f64),
    /// A `SMALLINT` value.
    SmallInt(i16),
    /// A `GEOGRAPHY(POINT, 4326)` value.
    GeographyPoint(GeographyValue),
    /// A `UUID` value.
    Uuid(Uuid),
    /// A `TIMESTAMPTZ` value.
    Timestamptz(TimestampUTC),
    /// A `BYTEA` value.
    Bytea(Vec<u8>),
}

impl ColumnValue {
    /// The SQL type of the column this value fits.
    #[must_use]
    pub const fn sql_type(&self) -> SqlType {
        match self {
            Self::DoublePrecision(_) => SqlType::DoublePrecision,
            Self::SmallInt(_) => SqlType::SmallInt,
            Self::GeographyPoint(_) => SqlType::GeographyPoint,
            Self::Uuid(_) => SqlType::Uuid,
            Self::Timestamptz(_) => SqlType::Timestamptz,
            Self::Bytea(_) => SqlType::Bytea,
        }
    }
}

/// A Rust type the columns of one [`SqlType`] hold.
pub trait ColumnValueType: Into<ColumnValue> + Sized {
    /// SQL type of the columns holding this type.
    const SQL_TYPE: SqlType;

    /// The value of this type `value` holds, or `value` back when it holds
    /// another type.
    ///
    /// # Errors
    ///
    /// Returns `value` when it holds another type.
    fn from_column_value(value: ColumnValue) -> Result<Self, ColumnValue>;
}

/// Implements [`ColumnValueType`] and `From<$rust> for ColumnValue` for each
/// variant.
macro_rules! column_value_types {
    ($($variant:ident($rust:ty)),* $(,)?) => {$(
        impl From<$rust> for ColumnValue {
            fn from(value: $rust) -> Self {
                Self::$variant(value)
            }
        }

        impl ColumnValueType for $rust {
            const SQL_TYPE: SqlType = SqlType::$variant;

            fn from_column_value(value: ColumnValue) -> Result<Self, ColumnValue> {
                match value {
                    ColumnValue::$variant(value) => Ok(value),
                    other => Err(other),
                }
            }
        }
    )*};
}

column_value_types!(
    DoublePrecision(f64),
    SmallInt(i16),
    GeographyPoint(GeographyValue),
    Uuid(Uuid),
    Timestamptz(TimestampUTC),
    Bytea(Vec<u8>),
);

/// `value` as the Rust type `T` of `table.column`.
///
/// # Errors
///
/// Returns [`TypedRowError::ColumnType`] when `value` holds another type.
pub fn column_value<T: ColumnValueType>(
    table: &'static str,
    column: &'static str,
    value: ColumnValue,
) -> Result<T, TypedRowError> {
    T::from_column_value(value).map_err(|value| {
        TypedRowError::ColumnType { table, column, expected: T::SQL_TYPE, given: value.sql_type() }
    })
}

/// Why a typed row could not be written or read.
#[derive(Debug, thiserror::Error)]
pub enum TypedRowError {
    /// No typed table of the requested kind has this name.
    #[error("no typed table of this kind is named `{0}`")]
    UnknownTable(String),
    /// The table has no shaped column of this name.
    #[error("`{table}` has no shaped column `{column}`")]
    UnknownColumn {
        /// The table.
        table: &'static str,
        /// The requested column.
        column: String,
    },
    /// The value does not fit the column's SQL type.
    #[error("`{table}.{column}` holds {expected:?} values, not {given:?}")]
    ColumnType {
        /// The table.
        table: &'static str,
        /// The column.
        column: &'static str,
        /// SQL type of the column.
        expected: SqlType,
        /// SQL type of the given value.
        given: SqlType,
    },
    /// A column an insert must fill has no value.
    #[error("`{table}.{column}` needs a value")]
    MissingValue {
        /// The table.
        table: &'static str,
        /// The column.
        column: &'static str,
    },
    /// The builder refused a value.
    #[error(transparent)]
    Validation(#[from] ValidationError),
    /// The builder lacks a mandatory related row.
    #[error(transparent)]
    Incomplete(#[from] IncompleteBuilderError),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] diesel::result::Error),
}

impl From<Infallible> for TypedRowError {
    fn from(never: Infallible) -> Self {
        match never {}
    }
}

impl<E: Into<Self>> From<BuilderError<E>> for TypedRowError {
    fn from(error: BuilderError<E>) -> Self {
        match error {
            BuilderError::Diesel(error) => Self::Database(error),
            BuilderError::Incomplete(error) => Self::Incomplete(error),
            BuilderError::Validation(error) => error.into(),
        }
    }
}

impl<L: Into<Self>, R: Into<Self>> From<EitherValidationError<L, R>> for TypedRowError {
    fn from(error: EitherValidationError<L, R>) -> Self {
        match error {
            EitherValidationError::Left(error) => error.into(),
            EitherValidationError::Right(error) => error.into(),
        }
    }
}
