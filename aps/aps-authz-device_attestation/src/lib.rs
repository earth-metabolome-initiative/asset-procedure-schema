pub mod sql_types {
    #[derive(
        Debug, Clone, Copy, ::diesel::query_builder::QueryId, ::diesel::sql_types::SqlType,
    )]
    #[diesel(postgres_type(name = "device_attestation", schema = "authz"))]
    #[cfg_attr(feature = "sqlite", diesel(sqlite_type(name = "Text")))]
    pub struct DeviceAttestation;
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
#[diesel(sql_type = self::sql_types::DeviceAttestation)]
pub enum DeviceAttestation {
    #[serde(rename = "chip-proven")]
    ChipProven,
    #[serde(rename = "app-attested")]
    AppAttested,
    #[serde(rename = "unproven")]
    Unproven,
}
impl ::diesel::serialize::ToSql<self::sql_types::DeviceAttestation, ::diesel::pg::Pg>
    for DeviceAttestation
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>,
    ) -> ::diesel::serialize::Result {
        let label: &[u8] = match *self {
            Self::ChipProven => b"chip-proven",
            Self::AppAttested => b"app-attested",
            Self::Unproven => b"unproven",
        };
        ::std::io::Write::write_all(out, label)?;
        Ok(::diesel::serialize::IsNull::No)
    }
}
impl ::diesel::deserialize::FromSql<self::sql_types::DeviceAttestation, ::diesel::pg::Pg>
    for DeviceAttestation
{
    fn from_sql(value: ::diesel::pg::PgValue<'_>) -> ::diesel::deserialize::Result<Self> {
        match value.as_bytes() {
            b"chip-proven" => Ok(Self::ChipProven),
            b"app-attested" => Ok(Self::AppAttested),
            b"unproven" => Ok(Self::Unproven),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {}",
                    "authz.device_attestation",
                    String::from_utf8_lossy(unknown)
                )
                .into())
            }
        }
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::serialize::ToSql<self::sql_types::DeviceAttestation, ::diesel::sqlite::Sqlite>
    for DeviceAttestation
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::sqlite::Sqlite>,
    ) -> ::diesel::serialize::Result {
        out.set_value(match *self {
            Self::ChipProven => "chip-proven",
            Self::AppAttested => "app-attested",
            Self::Unproven => "unproven",
        });
        Ok(::diesel::serialize::IsNull::No)
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::deserialize::FromSql<self::sql_types::DeviceAttestation, ::diesel::sqlite::Sqlite>
    for DeviceAttestation
{
    fn from_sql(
        mut value: ::diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> ::diesel::deserialize::Result<Self> {
        match value.read_text() {
            "chip-proven" => Ok(Self::ChipProven),
            "app-attested" => Ok(Self::AppAttested),
            "unproven" => Ok(Self::Unproven),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {unknown}",
                    "authz.device_attestation"
                )
                .into())
            }
        }
    }
}
