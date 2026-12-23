pub mod sql_types {
    #[derive(
        Debug, Clone, Copy, ::diesel::query_builder::QueryId, ::diesel::sql_types::SqlType,
    )]
    #[diesel(postgres_type(name = "connetto_retirement_cause", schema = "public"))]
    #[cfg_attr(feature = "sqlite", diesel(sqlite_type(name = "Text")))]
    pub struct ConnettoRetirementCause;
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
#[diesel(sql_type = self::sql_types::ConnettoRetirementCause)]
pub enum ConnettoRetirementCause {
    #[serde(rename = "context")]
    Context,
    #[serde(rename = "feed_gap")]
    FeedGap,
    #[serde(rename = "denied")]
    Denied,
    #[serde(rename = "operator")]
    Operator,
    #[serde(rename = "engine")]
    Engine,
    #[serde(rename = "table_refused")]
    TableRefused,
    #[serde(rename = "policies_changed")]
    PoliciesChanged,
    #[serde(rename = "released")]
    Released,
    #[serde(rename = "replaced")]
    Replaced,
    #[serde(rename = "kept")]
    Kept,
}
impl ::diesel::serialize::ToSql<self::sql_types::ConnettoRetirementCause, ::diesel::pg::Pg>
    for ConnettoRetirementCause
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>,
    ) -> ::diesel::serialize::Result {
        let label: &[u8] = match *self {
            Self::Context => b"context",
            Self::FeedGap => b"feed_gap",
            Self::Denied => b"denied",
            Self::Operator => b"operator",
            Self::Engine => b"engine",
            Self::TableRefused => b"table_refused",
            Self::PoliciesChanged => b"policies_changed",
            Self::Released => b"released",
            Self::Replaced => b"replaced",
            Self::Kept => b"kept",
        };
        ::std::io::Write::write_all(out, label)?;
        Ok(::diesel::serialize::IsNull::No)
    }
}
impl ::diesel::deserialize::FromSql<self::sql_types::ConnettoRetirementCause, ::diesel::pg::Pg>
    for ConnettoRetirementCause
{
    fn from_sql(value: ::diesel::pg::PgValue<'_>) -> ::diesel::deserialize::Result<Self> {
        match value.as_bytes() {
            b"context" => Ok(Self::Context),
            b"feed_gap" => Ok(Self::FeedGap),
            b"denied" => Ok(Self::Denied),
            b"operator" => Ok(Self::Operator),
            b"engine" => Ok(Self::Engine),
            b"table_refused" => Ok(Self::TableRefused),
            b"policies_changed" => Ok(Self::PoliciesChanged),
            b"released" => Ok(Self::Released),
            b"replaced" => Ok(Self::Replaced),
            b"kept" => Ok(Self::Kept),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {}",
                    "public.connetto_retirement_cause",
                    String::from_utf8_lossy(unknown)
                )
                .into())
            }
        }
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::serialize::ToSql<self::sql_types::ConnettoRetirementCause, ::diesel::sqlite::Sqlite>
    for ConnettoRetirementCause
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::sqlite::Sqlite>,
    ) -> ::diesel::serialize::Result {
        out.set_value(match *self {
            Self::Context => "context",
            Self::FeedGap => "feed_gap",
            Self::Denied => "denied",
            Self::Operator => "operator",
            Self::Engine => "engine",
            Self::TableRefused => "table_refused",
            Self::PoliciesChanged => "policies_changed",
            Self::Released => "released",
            Self::Replaced => "replaced",
            Self::Kept => "kept",
        });
        Ok(::diesel::serialize::IsNull::No)
    }
}
#[cfg(feature = "sqlite")]
impl
    ::diesel::deserialize::FromSql<
        self::sql_types::ConnettoRetirementCause,
        ::diesel::sqlite::Sqlite,
    > for ConnettoRetirementCause
{
    fn from_sql(
        mut value: ::diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> ::diesel::deserialize::Result<Self> {
        match value.read_text() {
            "context" => Ok(Self::Context),
            "feed_gap" => Ok(Self::FeedGap),
            "denied" => Ok(Self::Denied),
            "operator" => Ok(Self::Operator),
            "engine" => Ok(Self::Engine),
            "table_refused" => Ok(Self::TableRefused),
            "policies_changed" => Ok(Self::PoliciesChanged),
            "released" => Ok(Self::Released),
            "replaced" => Ok(Self::Replaced),
            "kept" => Ok(Self::Kept),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {unknown}",
                    "public.connetto_retirement_cause"
                )
                .into())
            }
        }
    }
}
