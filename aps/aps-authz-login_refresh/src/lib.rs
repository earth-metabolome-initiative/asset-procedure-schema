pub mod sql_types {
    #[derive(
        Debug, Clone, Copy, ::diesel::query_builder::QueryId, ::diesel::sql_types::SqlType,
    )]
    #[diesel(postgres_type(name = "login_refresh", schema = "authz"))]
    #[cfg_attr(feature = "sqlite", diesel(sqlite_type(name = "Text")))]
    pub struct LoginRefresh;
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
#[diesel(sql_type = self::sql_types::LoginRefresh)]
pub enum LoginRefresh {
    #[serde(rename = "rotated")]
    Rotated,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "revoked")]
    Revoked,
    #[serde(rename = "lapsed")]
    Lapsed,
    #[serde(rename = "blocked")]
    Blocked,
    #[serde(rename = "replayed")]
    Replayed,
}
impl ::diesel::serialize::ToSql<self::sql_types::LoginRefresh, ::diesel::pg::Pg> for LoginRefresh {
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>,
    ) -> ::diesel::serialize::Result {
        let label: &[u8] = match *self {
            Self::Rotated => b"rotated",
            Self::Unknown => b"unknown",
            Self::Revoked => b"revoked",
            Self::Lapsed => b"lapsed",
            Self::Blocked => b"blocked",
            Self::Replayed => b"replayed",
        };
        ::std::io::Write::write_all(out, label)?;
        Ok(::diesel::serialize::IsNull::No)
    }
}
impl ::diesel::deserialize::FromSql<self::sql_types::LoginRefresh, ::diesel::pg::Pg>
    for LoginRefresh
{
    fn from_sql(value: ::diesel::pg::PgValue<'_>) -> ::diesel::deserialize::Result<Self> {
        match value.as_bytes() {
            b"rotated" => Ok(Self::Rotated),
            b"unknown" => Ok(Self::Unknown),
            b"revoked" => Ok(Self::Revoked),
            b"lapsed" => Ok(Self::Lapsed),
            b"blocked" => Ok(Self::Blocked),
            b"replayed" => Ok(Self::Replayed),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {}",
                    "authz.login_refresh",
                    String::from_utf8_lossy(unknown)
                )
                .into())
            }
        }
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::serialize::ToSql<self::sql_types::LoginRefresh, ::diesel::sqlite::Sqlite>
    for LoginRefresh
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::sqlite::Sqlite>,
    ) -> ::diesel::serialize::Result {
        out.set_value(match *self {
            Self::Rotated => "rotated",
            Self::Unknown => "unknown",
            Self::Revoked => "revoked",
            Self::Lapsed => "lapsed",
            Self::Blocked => "blocked",
            Self::Replayed => "replayed",
        });
        Ok(::diesel::serialize::IsNull::No)
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::deserialize::FromSql<self::sql_types::LoginRefresh, ::diesel::sqlite::Sqlite>
    for LoginRefresh
{
    fn from_sql(
        mut value: ::diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> ::diesel::deserialize::Result<Self> {
        match value.read_text() {
            "rotated" => Ok(Self::Rotated),
            "unknown" => Ok(Self::Unknown),
            "revoked" => Ok(Self::Revoked),
            "lapsed" => Ok(Self::Lapsed),
            "blocked" => Ok(Self::Blocked),
            "replayed" => Ok(Self::Replayed),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {unknown}",
                    "authz.login_refresh"
                )
                .into())
            }
        }
    }
}
