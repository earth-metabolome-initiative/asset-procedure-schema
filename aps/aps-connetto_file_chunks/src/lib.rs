#[derive(
    Clone,
    Debug,
    Hash,
    Ord,
    PartialOrd,
    Eq,
    PartialEq,
    ::serde::Serialize,
    ::serde::Deserialize,
    ::diesel::Queryable,
    ::diesel::Selectable,
    ::diesel::Identifiable,
    ::diesel_builders::prelude::TableModel,
)]
/// Every chunk the store holds or is about to hold or reclaim, keyed by its
/// content hash.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(table_name = connetto_file_chunks)]
pub struct ConnettoFileChunk {
    /// 32-byte content hash of the chunk.
    id: Vec<u8>,
    /// Lifecycle of the chunk in the store.
    #[infallible]
    #[diesel(
        sql_type = ::aps_public_connetto_chunk_state::sql_types::ConnettoChunkState
    )]
    state: ::aps_public_connetto_chunk_state::ConnettoChunkState,
}
impl ::diesel_builders::ValidateColumn<connetto_file_chunks::id>
    for <connetto_file_chunks::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(id: &Vec<u8>) -> Result<(), Self::Error> {
        use diesel::Column;
        if id.len() != 32usize {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::connetto_file_chunks::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::connetto_file_chunks::id::NAME],
                "octet_length(id) = 32",
            ));
        }
        Ok(())
    }
}
