pub mod sql_types {
    #[derive(
        Debug, Clone, Copy, ::diesel::query_builder::QueryId, ::diesel::sql_types::SqlType,
    )]
    #[diesel(postgres_type(name = "connetto_settle_outcome", schema = "public"))]
    #[cfg_attr(feature = "sqlite", diesel(sqlite_type(name = "Text")))]
    pub struct ConnettoSettleOutcome;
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
#[diesel(sql_type = self::sql_types::ConnettoSettleOutcome)]
pub enum ConnettoSettleOutcome {
    #[serde(rename = "applied")]
    Applied,
    #[serde(rename = "rejected")]
    Rejected,
    #[serde(rename = "conflict")]
    Conflict,
}
impl ::diesel::serialize::ToSql<self::sql_types::ConnettoSettleOutcome, ::diesel::pg::Pg>
    for ConnettoSettleOutcome
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>,
    ) -> ::diesel::serialize::Result {
        let label: &[u8] = match *self {
            Self::Applied => b"applied",
            Self::Rejected => b"rejected",
            Self::Conflict => b"conflict",
        };
        ::std::io::Write::write_all(out, label)?;
        Ok(::diesel::serialize::IsNull::No)
    }
}
impl ::diesel::deserialize::FromSql<self::sql_types::ConnettoSettleOutcome, ::diesel::pg::Pg>
    for ConnettoSettleOutcome
{
    fn from_sql(value: ::diesel::pg::PgValue<'_>) -> ::diesel::deserialize::Result<Self> {
        match value.as_bytes() {
            b"applied" => Ok(Self::Applied),
            b"rejected" => Ok(Self::Rejected),
            b"conflict" => Ok(Self::Conflict),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {}",
                    "public.connetto_settle_outcome",
                    String::from_utf8_lossy(unknown)
                )
                .into())
            }
        }
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::serialize::ToSql<self::sql_types::ConnettoSettleOutcome, ::diesel::sqlite::Sqlite>
    for ConnettoSettleOutcome
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::sqlite::Sqlite>,
    ) -> ::diesel::serialize::Result {
        out.set_value(match *self {
            Self::Applied => "applied",
            Self::Rejected => "rejected",
            Self::Conflict => "conflict",
        });
        Ok(::diesel::serialize::IsNull::No)
    }
}
#[cfg(feature = "sqlite")]
impl
    ::diesel::deserialize::FromSql<self::sql_types::ConnettoSettleOutcome, ::diesel::sqlite::Sqlite>
    for ConnettoSettleOutcome
{
    fn from_sql(
        mut value: ::diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> ::diesel::deserialize::Result<Self> {
        match value.read_text() {
            "applied" => Ok(Self::Applied),
            "rejected" => Ok(Self::Rejected),
            "conflict" => Ok(Self::Conflict),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {unknown}",
                    "public.connetto_settle_outcome"
                )
                .into())
            }
        }
    }
}
