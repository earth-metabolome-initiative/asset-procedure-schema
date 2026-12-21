pub mod sql_types {
    #[derive(
        Debug, Clone, Copy, ::diesel::query_builder::QueryId, ::diesel::sql_types::SqlType,
    )]
    #[diesel(postgres_type(name = "submission_outcome", schema = "authz"))]
    #[cfg_attr(feature = "sqlite", diesel(sqlite_type(name = "Text")))]
    pub struct SubmissionOutcome;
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
#[diesel(sql_type = self::sql_types::SubmissionOutcome)]
pub enum SubmissionOutcome {
    #[serde(rename = "accepted")]
    Accepted,
    #[serde(rename = "dismissed")]
    Dismissed,
    #[serde(rename = "withdrawn")]
    Withdrawn,
}
impl ::diesel::serialize::ToSql<self::sql_types::SubmissionOutcome, ::diesel::pg::Pg>
    for SubmissionOutcome
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>,
    ) -> ::diesel::serialize::Result {
        let label: &[u8] = match *self {
            Self::Accepted => b"accepted",
            Self::Dismissed => b"dismissed",
            Self::Withdrawn => b"withdrawn",
        };
        ::std::io::Write::write_all(out, label)?;
        Ok(::diesel::serialize::IsNull::No)
    }
}
impl ::diesel::deserialize::FromSql<self::sql_types::SubmissionOutcome, ::diesel::pg::Pg>
    for SubmissionOutcome
{
    fn from_sql(value: ::diesel::pg::PgValue<'_>) -> ::diesel::deserialize::Result<Self> {
        match value.as_bytes() {
            b"accepted" => Ok(Self::Accepted),
            b"dismissed" => Ok(Self::Dismissed),
            b"withdrawn" => Ok(Self::Withdrawn),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {}",
                    "authz.submission_outcome",
                    String::from_utf8_lossy(unknown)
                )
                .into())
            }
        }
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::serialize::ToSql<self::sql_types::SubmissionOutcome, ::diesel::sqlite::Sqlite>
    for SubmissionOutcome
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::sqlite::Sqlite>,
    ) -> ::diesel::serialize::Result {
        out.set_value(match *self {
            Self::Accepted => "accepted",
            Self::Dismissed => "dismissed",
            Self::Withdrawn => "withdrawn",
        });
        Ok(::diesel::serialize::IsNull::No)
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::deserialize::FromSql<self::sql_types::SubmissionOutcome, ::diesel::sqlite::Sqlite>
    for SubmissionOutcome
{
    fn from_sql(
        mut value: ::diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> ::diesel::deserialize::Result<Self> {
        match value.read_text() {
            "accepted" => Ok(Self::Accepted),
            "dismissed" => Ok(Self::Dismissed),
            "withdrawn" => Ok(Self::Withdrawn),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {unknown}",
                    "authz.submission_outcome"
                )
                .into())
            }
        }
    }
}
