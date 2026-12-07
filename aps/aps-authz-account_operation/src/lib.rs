pub mod sql_types {
    #[derive(
        Debug, Clone, Copy, ::diesel::query_builder::QueryId, ::diesel::sql_types::SqlType,
    )]
    #[diesel(postgres_type(name = "account_operation", schema = "authz"))]
    #[cfg_attr(feature = "sqlite", diesel(sqlite_type(name = "Text")))]
    pub struct AccountOperation;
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
#[diesel(sql_type = self::sql_types::AccountOperation)]
pub enum AccountOperation {
    #[serde(rename = "logged_in")]
    LoggedIn,
    #[serde(rename = "logged_out")]
    LoggedOut,
    #[serde(rename = "session_revoked")]
    SessionRevoked,
    #[serde(rename = "token_replayed")]
    TokenReplayed,
    #[serde(rename = "ended_by_owner")]
    EndedByOwner,
    #[serde(rename = "ended_all")]
    EndedAll,
    #[serde(rename = "ended_others")]
    EndedOthers,
    #[serde(rename = "ended_by_ban")]
    EndedByBan,
    #[serde(rename = "capability_minted")]
    CapabilityMinted,
    #[serde(rename = "permission_change")]
    PermissionChange,
    #[serde(rename = "banned")]
    Banned,
    #[serde(rename = "ban_lifted")]
    BanLifted,
    #[serde(rename = "bot_registered")]
    BotRegistered,
    #[serde(rename = "bot_list_registered")]
    BotListRegistered,
    #[serde(rename = "bot_key_rotated")]
    BotKeyRotated,
    #[serde(rename = "bot_removed")]
    BotRemoved,
    #[serde(rename = "bot_login_refused")]
    BotLoginRefused,
}
impl ::diesel::serialize::ToSql<self::sql_types::AccountOperation, ::diesel::pg::Pg>
    for AccountOperation
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>,
    ) -> ::diesel::serialize::Result {
        let label: &[u8] = match *self {
            Self::LoggedIn => b"logged_in",
            Self::LoggedOut => b"logged_out",
            Self::SessionRevoked => b"session_revoked",
            Self::TokenReplayed => b"token_replayed",
            Self::EndedByOwner => b"ended_by_owner",
            Self::EndedAll => b"ended_all",
            Self::EndedOthers => b"ended_others",
            Self::EndedByBan => b"ended_by_ban",
            Self::CapabilityMinted => b"capability_minted",
            Self::PermissionChange => b"permission_change",
            Self::Banned => b"banned",
            Self::BanLifted => b"ban_lifted",
            Self::BotRegistered => b"bot_registered",
            Self::BotListRegistered => b"bot_list_registered",
            Self::BotKeyRotated => b"bot_key_rotated",
            Self::BotRemoved => b"bot_removed",
            Self::BotLoginRefused => b"bot_login_refused",
        };
        ::std::io::Write::write_all(out, label)?;
        Ok(::diesel::serialize::IsNull::No)
    }
}
impl ::diesel::deserialize::FromSql<self::sql_types::AccountOperation, ::diesel::pg::Pg>
    for AccountOperation
{
    fn from_sql(value: ::diesel::pg::PgValue<'_>) -> ::diesel::deserialize::Result<Self> {
        match value.as_bytes() {
            b"logged_in" => Ok(Self::LoggedIn),
            b"logged_out" => Ok(Self::LoggedOut),
            b"session_revoked" => Ok(Self::SessionRevoked),
            b"token_replayed" => Ok(Self::TokenReplayed),
            b"ended_by_owner" => Ok(Self::EndedByOwner),
            b"ended_all" => Ok(Self::EndedAll),
            b"ended_others" => Ok(Self::EndedOthers),
            b"ended_by_ban" => Ok(Self::EndedByBan),
            b"capability_minted" => Ok(Self::CapabilityMinted),
            b"permission_change" => Ok(Self::PermissionChange),
            b"banned" => Ok(Self::Banned),
            b"ban_lifted" => Ok(Self::BanLifted),
            b"bot_registered" => Ok(Self::BotRegistered),
            b"bot_list_registered" => Ok(Self::BotListRegistered),
            b"bot_key_rotated" => Ok(Self::BotKeyRotated),
            b"bot_removed" => Ok(Self::BotRemoved),
            b"bot_login_refused" => Ok(Self::BotLoginRefused),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {}",
                    "authz.account_operation",
                    String::from_utf8_lossy(unknown)
                )
                .into())
            }
        }
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::serialize::ToSql<self::sql_types::AccountOperation, ::diesel::sqlite::Sqlite>
    for AccountOperation
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::sqlite::Sqlite>,
    ) -> ::diesel::serialize::Result {
        out.set_value(match *self {
            Self::LoggedIn => "logged_in",
            Self::LoggedOut => "logged_out",
            Self::SessionRevoked => "session_revoked",
            Self::TokenReplayed => "token_replayed",
            Self::EndedByOwner => "ended_by_owner",
            Self::EndedAll => "ended_all",
            Self::EndedOthers => "ended_others",
            Self::EndedByBan => "ended_by_ban",
            Self::CapabilityMinted => "capability_minted",
            Self::PermissionChange => "permission_change",
            Self::Banned => "banned",
            Self::BanLifted => "ban_lifted",
            Self::BotRegistered => "bot_registered",
            Self::BotListRegistered => "bot_list_registered",
            Self::BotKeyRotated => "bot_key_rotated",
            Self::BotRemoved => "bot_removed",
            Self::BotLoginRefused => "bot_login_refused",
        });
        Ok(::diesel::serialize::IsNull::No)
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::deserialize::FromSql<self::sql_types::AccountOperation, ::diesel::sqlite::Sqlite>
    for AccountOperation
{
    fn from_sql(
        mut value: ::diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> ::diesel::deserialize::Result<Self> {
        match value.read_text() {
            "logged_in" => Ok(Self::LoggedIn),
            "logged_out" => Ok(Self::LoggedOut),
            "session_revoked" => Ok(Self::SessionRevoked),
            "token_replayed" => Ok(Self::TokenReplayed),
            "ended_by_owner" => Ok(Self::EndedByOwner),
            "ended_all" => Ok(Self::EndedAll),
            "ended_others" => Ok(Self::EndedOthers),
            "ended_by_ban" => Ok(Self::EndedByBan),
            "capability_minted" => Ok(Self::CapabilityMinted),
            "permission_change" => Ok(Self::PermissionChange),
            "banned" => Ok(Self::Banned),
            "ban_lifted" => Ok(Self::BanLifted),
            "bot_registered" => Ok(Self::BotRegistered),
            "bot_list_registered" => Ok(Self::BotListRegistered),
            "bot_key_rotated" => Ok(Self::BotKeyRotated),
            "bot_removed" => Ok(Self::BotRemoved),
            "bot_login_refused" => Ok(Self::BotLoginRefused),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {unknown}",
                    "authz.account_operation"
                )
                .into())
            }
        }
    }
}
