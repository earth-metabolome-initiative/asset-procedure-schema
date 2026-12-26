pub mod sql_types {
    #[derive(
        Debug, Clone, Copy, ::diesel::query_builder::QueryId, ::diesel::sql_types::SqlType,
    )]
    #[diesel(postgres_type(name = "value_storage", schema = "public"))]
    #[cfg_attr(feature = "sqlite", diesel(sqlite_type(name = "Text")))]
    pub struct ValueStorage;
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
#[diesel(sql_type = self::sql_types::ValueStorage)]
pub enum ValueStorage {
    #[serde(rename = "float")]
    Float,
    #[serde(rename = "integer")]
    Integer,
    #[serde(rename = "boolean")]
    Boolean,
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "instant")]
    Instant,
    #[serde(rename = "point")]
    Point,
    #[serde(rename = "uuid")]
    Uuid,
    #[serde(rename = "asset")]
    Asset,
    #[serde(rename = "asset_model")]
    AssetModel,
    #[serde(rename = "asset_collection")]
    AssetCollection,
}
impl ::diesel::serialize::ToSql<self::sql_types::ValueStorage, ::diesel::pg::Pg> for ValueStorage {
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>,
    ) -> ::diesel::serialize::Result {
        let label: &[u8] = match *self {
            Self::Float => b"float",
            Self::Integer => b"integer",
            Self::Boolean => b"boolean",
            Self::Text => b"text",
            Self::Instant => b"instant",
            Self::Point => b"point",
            Self::Uuid => b"uuid",
            Self::Asset => b"asset",
            Self::AssetModel => b"asset_model",
            Self::AssetCollection => b"asset_collection",
        };
        ::std::io::Write::write_all(out, label)?;
        Ok(::diesel::serialize::IsNull::No)
    }
}
impl ::diesel::deserialize::FromSql<self::sql_types::ValueStorage, ::diesel::pg::Pg>
    for ValueStorage
{
    fn from_sql(value: ::diesel::pg::PgValue<'_>) -> ::diesel::deserialize::Result<Self> {
        match value.as_bytes() {
            b"float" => Ok(Self::Float),
            b"integer" => Ok(Self::Integer),
            b"boolean" => Ok(Self::Boolean),
            b"text" => Ok(Self::Text),
            b"instant" => Ok(Self::Instant),
            b"point" => Ok(Self::Point),
            b"uuid" => Ok(Self::Uuid),
            b"asset" => Ok(Self::Asset),
            b"asset_model" => Ok(Self::AssetModel),
            b"asset_collection" => Ok(Self::AssetCollection),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {}",
                    "public.value_storage",
                    String::from_utf8_lossy(unknown)
                )
                .into())
            }
        }
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::serialize::ToSql<self::sql_types::ValueStorage, ::diesel::sqlite::Sqlite>
    for ValueStorage
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::sqlite::Sqlite>,
    ) -> ::diesel::serialize::Result {
        out.set_value(match *self {
            Self::Float => "float",
            Self::Integer => "integer",
            Self::Boolean => "boolean",
            Self::Text => "text",
            Self::Instant => "instant",
            Self::Point => "point",
            Self::Uuid => "uuid",
            Self::Asset => "asset",
            Self::AssetModel => "asset_model",
            Self::AssetCollection => "asset_collection",
        });
        Ok(::diesel::serialize::IsNull::No)
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::deserialize::FromSql<self::sql_types::ValueStorage, ::diesel::sqlite::Sqlite>
    for ValueStorage
{
    fn from_sql(
        mut value: ::diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> ::diesel::deserialize::Result<Self> {
        match value.read_text() {
            "float" => Ok(Self::Float),
            "integer" => Ok(Self::Integer),
            "boolean" => Ok(Self::Boolean),
            "text" => Ok(Self::Text),
            "instant" => Ok(Self::Instant),
            "point" => Ok(Self::Point),
            "uuid" => Ok(Self::Uuid),
            "asset" => Ok(Self::Asset),
            "asset_model" => Ok(Self::AssetModel),
            "asset_collection" => Ok(Self::AssetCollection),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {unknown}",
                    "public.value_storage"
                )
                .into())
            }
        }
    }
}
