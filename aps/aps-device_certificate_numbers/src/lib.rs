#[derive(
    Clone,
    Default,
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
/// Per-issuer counters used to allocate device certificate numbers.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(table_name = device_certificate_numbers)]
pub struct DeviceCertificateNumber {
    /// 32-byte identifier of the issuer whose counter is stored.
    id: Vec<u8>,
    /// Most recently allocated positive certificate number for the issuer.
    last_number: i64,
}
impl ::diesel_builders::ValidateColumn<device_certificate_numbers::id>
    for <device_certificate_numbers::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(id: &Vec<u8>) -> Result<(), Self::Error> {
        use diesel::Column;
        if id.len() != 32usize {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::device_certificate_numbers::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::device_certificate_numbers::id::NAME],
                    "octet_length(id) = 32",
                ),
            );
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<device_certificate_numbers::last_number>
    for <device_certificate_numbers::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(last_number: &i64) -> Result<(), Self::Error> {
        use diesel::Column;
        if last_number <= &0i64 {
            return Err(
                ::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::device_certificate_numbers::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::device_certificate_numbers::last_number::NAME,
                    0f64,
                ),
            );
        }
        Ok(())
    }
}
