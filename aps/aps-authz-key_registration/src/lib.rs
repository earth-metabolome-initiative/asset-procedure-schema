pub mod sql_types {
    #[derive(
        Debug, Clone, Copy, ::diesel::query_builder::QueryId, ::diesel::sql_types::SqlType,
    )]
    #[diesel(postgres_type(name = "key_registration", schema = "authz"))]
    #[cfg_attr(feature = "sqlite", diesel(sqlite_type(name = "Text")))]
    pub struct KeyRegistration;
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    ::serde::Serialize,
    ::serde::Deserialize,
    ::diesel::AsExpression,
    ::diesel::FromSqlRow,
)]
#[diesel(sql_type = self::sql_types::KeyRegistration)]
pub enum KeyRegistration {
    #[serde(rename = "registered")]
    Registered,
    #[serde(rename = "rotated")]
    Rotated,
    #[serde(rename = "unchanged")]
    Unchanged,
}
impl ::diesel::serialize::ToSql<self::sql_types::KeyRegistration, ::diesel::pg::Pg>
    for KeyRegistration
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>,
    ) -> ::diesel::serialize::Result {
        let label: &[u8] = match *self {
            Self::Registered => b"registered",
            Self::Rotated => b"rotated",
            Self::Unchanged => b"unchanged",
        };
        ::std::io::Write::write_all(out, label)?;
        Ok(::diesel::serialize::IsNull::No)
    }
}
impl ::diesel::deserialize::FromSql<self::sql_types::KeyRegistration, ::diesel::pg::Pg>
    for KeyRegistration
{
    fn from_sql(value: ::diesel::pg::PgValue<'_>) -> ::diesel::deserialize::Result<Self> {
        match value.as_bytes() {
            b"registered" => Ok(Self::Registered),
            b"rotated" => Ok(Self::Rotated),
            b"unchanged" => Ok(Self::Unchanged),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {}",
                    "authz.key_registration",
                    String::from_utf8_lossy(unknown)
                )
                .into())
            }
        }
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::serialize::ToSql<self::sql_types::KeyRegistration, ::diesel::sqlite::Sqlite>
    for KeyRegistration
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::sqlite::Sqlite>,
    ) -> ::diesel::serialize::Result {
        out.set_value(match *self {
            Self::Registered => "registered",
            Self::Rotated => "rotated",
            Self::Unchanged => "unchanged",
        });
        Ok(::diesel::serialize::IsNull::No)
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::deserialize::FromSql<self::sql_types::KeyRegistration, ::diesel::sqlite::Sqlite>
    for KeyRegistration
{
    fn from_sql(
        mut value: ::diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> ::diesel::deserialize::Result<Self> {
        match value.read_text() {
            "registered" => Ok(Self::Registered),
            "rotated" => Ok(Self::Rotated),
            "unchanged" => Ok(Self::Unchanged),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {unknown}",
                    "authz.key_registration"
                )
                .into())
            }
        }
    }
}
