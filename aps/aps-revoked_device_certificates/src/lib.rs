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
/// Revoked device certificates retained through expiration and acceptance skew.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(primary_key(issuer, serial))]
#[diesel(table_name = revoked_device_certificates)]
pub struct RevokedDeviceCertificate {
    /// 32-byte identifier of the revoked certificate's issuer.
    issuer: Vec<u8>,
    /// Revoked certificate serial encoded in 16 bytes.
    serial: Vec<u8>,
    /// Time certificate revocation was recorded.
    #[infallible]
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    revoked_at: ::rosetta_utc::TimestampUTC,
    /// Certificate expiration time used with acceptance skew to determine
    /// retention.
    #[infallible]
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    expires_at: ::rosetta_utc::TimestampUTC,
}
impl ::diesel_builders::ValidateColumn<revoked_device_certificates::issuer>
    for <revoked_device_certificates::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(issuer: &Vec<u8>) -> Result<(), Self::Error> {
        use diesel::Column;
        if issuer.len() != 32usize {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::revoked_device_certificates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::revoked_device_certificates::issuer::NAME],
                    "octet_length(issuer) = 32",
                ),
            );
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<revoked_device_certificates::serial>
    for <revoked_device_certificates::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(serial: &Vec<u8>) -> Result<(), Self::Error> {
        use diesel::Column;
        if serial.len() != 16usize {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::revoked_device_certificates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::revoked_device_certificates::serial::NAME],
                    "octet_length(serial) = 16",
                ),
            );
        }
        Ok(())
    }
}
impl RevokedDeviceCertificate {
    /// Returns the primary key of this row.
    #[inline]
    #[must_use]
    pub fn key(&self) -> RevokedDeviceCertificateKey {
        RevokedDeviceCertificateKey { issuer: self.issuer.clone(), serial: self.serial.clone() }
    }
}
/// The primary key of a row of `revoked_device_certificates`.
#[derive(
    Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
)]
pub struct RevokedDeviceCertificateKey {
    /// The `issuer` column of the key.
    pub issuer: Vec<u8>,
    /// The `serial` column of the key.
    pub serial: Vec<u8>,
}
/// Sets the primary key of a `revoked_device_certificates` row from one key on
/// its builder.
pub trait SetRevokedDeviceCertificateKey: Sized {
    /// Sets every column of the primary key from `key`.
    fn key_ref(&mut self, key: RevokedDeviceCertificateKey) -> &mut Self;
    /// Sets every column of the primary key from `key`.
    #[inline]
    #[must_use]
    fn key(mut self, key: RevokedDeviceCertificateKey) -> Self {
        self.key_ref(key);
        self
    }
}
impl<T> SetRevokedDeviceCertificateKey for T
where
    T: ::diesel::associations::HasTable<Table = revoked_device_certificates::table>
        + ::diesel_builders::SetColumn<revoked_device_certificates::issuer>
        + ::diesel_builders::SetColumn<revoked_device_certificates::serial>,
{
    #[inline]
    fn key_ref(&mut self, key: RevokedDeviceCertificateKey) -> &mut Self {
        ::diesel_builders::SetColumn::<revoked_device_certificates::issuer>::set_column(
            self, key.issuer,
        );
        ::diesel_builders::SetColumn::<revoked_device_certificates::serial>::set_column(
            self, key.serial,
        );
        self
    }
}
/// Checks and sets the primary key of a `revoked_device_certificates` row from
/// one key on its builder.
pub trait TrySetRevokedDeviceCertificateKey: Sized {
    /// Checks and sets every column of the primary key from `key`.
    ///
    /// # Errors
    ///
    /// Returns a validation error if a column or a propagated value is
    /// rejected.
    fn try_key_ref(
        &mut self,
        key: RevokedDeviceCertificateKey,
    ) -> Result<&mut Self, ::validation_errors::ValidationError>;
    /// Checks and sets every column of the primary key from `key`.
    ///
    /// # Errors
    ///
    /// Returns a validation error if a column or a propagated value is
    /// rejected.
    #[inline]
    fn try_key(
        mut self,
        key: RevokedDeviceCertificateKey,
    ) -> Result<Self, ::validation_errors::ValidationError> {
        self.try_key_ref(key)?;
        Ok(self)
    }
}
impl<T> TrySetRevokedDeviceCertificateKey for T
where
    T: ::diesel::associations::HasTable<Table = revoked_device_certificates::table>
        + ::diesel_builders::TrySetColumn<revoked_device_certificates::issuer>
        + ::diesel_builders::TrySetColumn<revoked_device_certificates::serial>,
    ::validation_errors::ValidationError:
        From<<T as ::diesel_builders::ValidateColumn<revoked_device_certificates::issuer>>::Error>,
    ::validation_errors::ValidationError:
        From<<T as ::diesel_builders::ValidateColumn<revoked_device_certificates::serial>>::Error>,
{
    #[inline]
    fn try_key_ref(
        &mut self,
        key: RevokedDeviceCertificateKey,
    ) -> Result<&mut Self, ::validation_errors::ValidationError> {
        ::diesel_builders::TrySetColumn::<revoked_device_certificates::issuer>::try_set_column(
            self, key.issuer,
        )?;
        ::diesel_builders::TrySetColumn::<revoked_device_certificates::serial>::try_set_column(
            self, key.serial,
        )?;
        Ok(self)
    }
}
impl ::diesel::expression_methods::EqAll<RevokedDeviceCertificateKey>
    for (revoked_device_certificates::issuer, revoked_device_certificates::serial)
{
    type Output = <(
        revoked_device_certificates::issuer,
        revoked_device_certificates::serial,
    ) as ::diesel::expression_methods::EqAll<(Vec<u8>, Vec<u8>)>>::Output;
    #[inline]
    fn eq_all(self, key: RevokedDeviceCertificateKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(self, (key.issuer, key.serial))
    }
}
