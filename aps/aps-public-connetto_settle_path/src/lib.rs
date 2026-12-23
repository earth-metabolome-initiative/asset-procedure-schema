pub mod sql_types {
    #[derive(
        Debug, Clone, Copy, ::diesel::query_builder::QueryId, ::diesel::sql_types::SqlType,
    )]
    #[diesel(postgres_type(name = "connetto_settle_path", schema = "public"))]
    #[cfg_attr(feature = "sqlite", diesel(sqlite_type(name = "Text")))]
    pub struct ConnettoSettlePath;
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
#[diesel(sql_type = self::sql_types::ConnettoSettlePath)]
pub enum ConnettoSettlePath {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "restore")]
    Restore,
    #[serde(rename = "courier")]
    Courier,
}
impl ::diesel::serialize::ToSql<self::sql_types::ConnettoSettlePath, ::diesel::pg::Pg>
    for ConnettoSettlePath
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>,
    ) -> ::diesel::serialize::Result {
        let label: &[u8] = match *self {
            Self::Direct => b"direct",
            Self::Restore => b"restore",
            Self::Courier => b"courier",
        };
        ::std::io::Write::write_all(out, label)?;
        Ok(::diesel::serialize::IsNull::No)
    }
}
impl ::diesel::deserialize::FromSql<self::sql_types::ConnettoSettlePath, ::diesel::pg::Pg>
    for ConnettoSettlePath
{
    fn from_sql(value: ::diesel::pg::PgValue<'_>) -> ::diesel::deserialize::Result<Self> {
        match value.as_bytes() {
            b"direct" => Ok(Self::Direct),
            b"restore" => Ok(Self::Restore),
            b"courier" => Ok(Self::Courier),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {}",
                    "public.connetto_settle_path",
                    String::from_utf8_lossy(unknown)
                )
                .into())
            }
        }
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::serialize::ToSql<self::sql_types::ConnettoSettlePath, ::diesel::sqlite::Sqlite>
    for ConnettoSettlePath
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::sqlite::Sqlite>,
    ) -> ::diesel::serialize::Result {
        out.set_value(match *self {
            Self::Direct => "direct",
            Self::Restore => "restore",
            Self::Courier => "courier",
        });
        Ok(::diesel::serialize::IsNull::No)
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::deserialize::FromSql<self::sql_types::ConnettoSettlePath, ::diesel::sqlite::Sqlite>
    for ConnettoSettlePath
{
    fn from_sql(
        mut value: ::diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> ::diesel::deserialize::Result<Self> {
        match value.read_text() {
            "direct" => Ok(Self::Direct),
            "restore" => Ok(Self::Restore),
            "courier" => Ok(Self::Courier),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {unknown}",
                    "public.connetto_settle_path"
                )
                .into())
            }
        }
    }
}
