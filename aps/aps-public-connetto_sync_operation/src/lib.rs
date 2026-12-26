pub mod sql_types {
    #[derive(
        Debug, Clone, Copy, ::diesel::query_builder::QueryId, ::diesel::sql_types::SqlType,
    )]
    #[diesel(postgres_type(name = "connetto_sync_operation", schema = "public"))]
    #[cfg_attr(feature = "sqlite", diesel(sqlite_type(name = "Text")))]
    pub struct ConnettoSyncOperation;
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
#[diesel(sql_type = self::sql_types::ConnettoSyncOperation)]
pub enum ConnettoSyncOperation {
    #[serde(rename = "write_forked")]
    WriteForked,
    #[serde(rename = "write_redelivered")]
    WriteRedelivered,
    #[serde(rename = "write_couriered")]
    WriteCouriered,
    #[serde(rename = "data_downloaded")]
    DataDownloaded,
    #[serde(rename = "data_erased")]
    DataErased,
    #[serde(rename = "content_carried")]
    ContentCarried,
}
impl ::diesel::serialize::ToSql<self::sql_types::ConnettoSyncOperation, ::diesel::pg::Pg>
    for ConnettoSyncOperation
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>,
    ) -> ::diesel::serialize::Result {
        let label: &[u8] = match *self {
            Self::WriteForked => b"write_forked",
            Self::WriteRedelivered => b"write_redelivered",
            Self::WriteCouriered => b"write_couriered",
            Self::DataDownloaded => b"data_downloaded",
            Self::DataErased => b"data_erased",
            Self::ContentCarried => b"content_carried",
        };
        ::std::io::Write::write_all(out, label)?;
        Ok(::diesel::serialize::IsNull::No)
    }
}
impl ::diesel::deserialize::FromSql<self::sql_types::ConnettoSyncOperation, ::diesel::pg::Pg>
    for ConnettoSyncOperation
{
    fn from_sql(value: ::diesel::pg::PgValue<'_>) -> ::diesel::deserialize::Result<Self> {
        match value.as_bytes() {
            b"write_forked" => Ok(Self::WriteForked),
            b"write_redelivered" => Ok(Self::WriteRedelivered),
            b"write_couriered" => Ok(Self::WriteCouriered),
            b"data_downloaded" => Ok(Self::DataDownloaded),
            b"data_erased" => Ok(Self::DataErased),
            b"content_carried" => Ok(Self::ContentCarried),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {}",
                    "public.connetto_sync_operation",
                    String::from_utf8_lossy(unknown)
                )
                .into())
            }
        }
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::serialize::ToSql<self::sql_types::ConnettoSyncOperation, ::diesel::sqlite::Sqlite>
    for ConnettoSyncOperation
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::sqlite::Sqlite>,
    ) -> ::diesel::serialize::Result {
        out.set_value(match *self {
            Self::WriteForked => "write_forked",
            Self::WriteRedelivered => "write_redelivered",
            Self::WriteCouriered => "write_couriered",
            Self::DataDownloaded => "data_downloaded",
            Self::DataErased => "data_erased",
            Self::ContentCarried => "content_carried",
        });
        Ok(::diesel::serialize::IsNull::No)
    }
}
#[cfg(feature = "sqlite")]
impl
    ::diesel::deserialize::FromSql<self::sql_types::ConnettoSyncOperation, ::diesel::sqlite::Sqlite>
    for ConnettoSyncOperation
{
    fn from_sql(
        mut value: ::diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> ::diesel::deserialize::Result<Self> {
        match value.read_text() {
            "write_forked" => Ok(Self::WriteForked),
            "write_redelivered" => Ok(Self::WriteRedelivered),
            "write_couriered" => Ok(Self::WriteCouriered),
            "data_downloaded" => Ok(Self::DataDownloaded),
            "data_erased" => Ok(Self::DataErased),
            "content_carried" => Ok(Self::ContentCarried),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {unknown}",
                    "public.connetto_sync_operation"
                )
                .into())
            }
        }
    }
}
