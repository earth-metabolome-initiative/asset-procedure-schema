pub mod sql_types {
    #[derive(
        Debug, Clone, Copy, ::diesel::query_builder::QueryId, ::diesel::sql_types::SqlType,
    )]
    #[diesel(postgres_type(name = "connetto_chunk_state", schema = "public"))]
    #[cfg_attr(feature = "sqlite", diesel(sqlite_type(name = "Text")))]
    pub struct ConnettoChunkState;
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
#[diesel(sql_type = self::sql_types::ConnettoChunkState)]
pub enum ConnettoChunkState {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "stored")]
    Stored,
    #[serde(rename = "deleting")]
    Deleting,
}
impl ::diesel::serialize::ToSql<self::sql_types::ConnettoChunkState, ::diesel::pg::Pg>
    for ConnettoChunkState
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>,
    ) -> ::diesel::serialize::Result {
        let label: &[u8] = match *self {
            Self::Pending => b"pending",
            Self::Stored => b"stored",
            Self::Deleting => b"deleting",
        };
        ::std::io::Write::write_all(out, label)?;
        Ok(::diesel::serialize::IsNull::No)
    }
}
impl ::diesel::deserialize::FromSql<self::sql_types::ConnettoChunkState, ::diesel::pg::Pg>
    for ConnettoChunkState
{
    fn from_sql(value: ::diesel::pg::PgValue<'_>) -> ::diesel::deserialize::Result<Self> {
        match value.as_bytes() {
            b"pending" => Ok(Self::Pending),
            b"stored" => Ok(Self::Stored),
            b"deleting" => Ok(Self::Deleting),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {}",
                    "public.connetto_chunk_state",
                    String::from_utf8_lossy(unknown)
                )
                .into())
            }
        }
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::serialize::ToSql<self::sql_types::ConnettoChunkState, ::diesel::sqlite::Sqlite>
    for ConnettoChunkState
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::sqlite::Sqlite>,
    ) -> ::diesel::serialize::Result {
        out.set_value(match *self {
            Self::Pending => "pending",
            Self::Stored => "stored",
            Self::Deleting => "deleting",
        });
        Ok(::diesel::serialize::IsNull::No)
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::deserialize::FromSql<self::sql_types::ConnettoChunkState, ::diesel::sqlite::Sqlite>
    for ConnettoChunkState
{
    fn from_sql(
        mut value: ::diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> ::diesel::deserialize::Result<Self> {
        match value.read_text() {
            "pending" => Ok(Self::Pending),
            "stored" => Ok(Self::Stored),
            "deleting" => Ok(Self::Deleting),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {unknown}",
                    "public.connetto_chunk_state"
                )
                .into())
            }
        }
    }
}
