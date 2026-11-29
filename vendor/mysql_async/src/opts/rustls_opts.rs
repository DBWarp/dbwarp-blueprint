#![cfg(feature = "rustls-tls")]

use rustls::pki_types::{
    pem::PemObject, CertificateDer, PrivateKeyDer, PrivatePkcs1KeyDer,
};

use std::{borrow::Cow, path::Path};

use super::PathOrBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ClientIdentity {
    cert_chain: PathOrBuf<'static>,
    priv_key: PathOrBuf<'static>,
}

impl ClientIdentity {
    /// Creates new identity.
    ///
    /// `cert_chain` - certificate chain (in PEM or DER)
    /// `priv_key` - private key (in DER or PEM) (it'll take the first one)
    pub fn new(cert_chain: PathOrBuf<'static>, priv_key: PathOrBuf<'static>) -> Self {
        Self {
            cert_chain,
            priv_key,
        }
    }

    /// Sets the certificate chain path (in DER or PEM).
    pub fn with_cert_chain(mut self, cert_chain: PathOrBuf<'static>) -> Self {
        self.cert_chain = cert_chain;
        self
    }

    /// Sets the private key path (in DER or PEM) (it'll take the first one).
    pub fn with_priv_key<T>(mut self, priv_key: PathOrBuf<'static>) -> Self
    where
        T: Into<Cow<'static, Path>>,
    {
        self.priv_key = priv_key;
        self
    }

    /// Returns the certificate chain.
    pub fn cert_chain(&self) -> PathOrBuf<'_> {
        self.cert_chain.borrow()
    }

    /// Returns the private key.
    pub fn priv_key(&self) -> PathOrBuf<'_> {
        self.priv_key.borrow()
    }

    pub(crate) async fn load(
        &self,
    ) -> crate::Result<(Vec<CertificateDer<'static>>, PrivateKeyDer<'static>)> {
        let cert_data = self.cert_chain.read().await?;
        let key_data = self.priv_key.read().await?;

        let mut cert_chain = Vec::new();
        if std::str::from_utf8(&cert_data).is_err() {
            cert_chain.push(CertificateDer::from(cert_data.into_owned()));
        } else {
            for cert in CertificateDer::pem_slice_iter(&cert_data) {
                cert_chain.push(cert.map_err(|error| crate::Error::Other(Box::new(error)))?);
            }
        }

        let priv_key = if std::str::from_utf8(&key_data).is_err() {
            Some(PrivateKeyDer::Pkcs1(PrivatePkcs1KeyDer::from(
                key_data.into_owned(),
            )))
        } else {
            let mut priv_key = None;
            for key in PrivatePkcs1KeyDer::pem_slice_iter(&key_data).take(1) {
                let key = key.map_err(|error| crate::Error::Other(Box::new(error)))?;
                priv_key = Some(PrivateKeyDer::Pkcs1(key));
            }
            priv_key
        };

        Ok((
            cert_chain,
            priv_key.ok_or_else(|| crate::Error::from(crate::DriverError::NoKeyFound))?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn pem_identity_keeps_the_existing_rsa_key_contract() {
        let certificate = b"-----BEGIN CERTIFICATE-----\nAQID\n-----END CERTIFICATE-----\n";
        let private_key =
            b"-----BEGIN RSA PRIVATE KEY-----\nBAUG\n-----END RSA PRIVATE KEY-----\n";
        let identity = ClientIdentity::new(certificate.to_vec().into(), private_key.to_vec().into());

        let (chain, key) = identity.load().await.unwrap();
        assert_eq!(chain.len(), 1);
        assert_eq!(chain[0].as_ref(), &[1, 2, 3]);
        assert!(matches!(key, PrivateKeyDer::Pkcs1(_)));
        assert_eq!(key.secret_der(), &[4, 5, 6]);
    }

    #[tokio::test]
    async fn pem_identity_still_rejects_non_rsa_keys() {
        let certificate = b"-----BEGIN CERTIFICATE-----\nAQID\n-----END CERTIFICATE-----\n";
        let private_key = b"-----BEGIN PRIVATE KEY-----\nBAUG\n-----END PRIVATE KEY-----\n";
        let identity = ClientIdentity::new(certificate.to_vec().into(), private_key.to_vec().into());

        let error = identity.load().await.expect_err("PKCS8 was not previously accepted here");
        assert!(matches!(error, crate::Error::Driver(crate::DriverError::NoKeyFound)));
    }

    #[tokio::test]
    async fn pem_identity_fails_closed_on_malformed_input() {
        let certificate = b"-----BEGIN CERTIFICATE-----\nnot-base64!\n";
        let private_key =
            b"-----BEGIN RSA PRIVATE KEY-----\nBAUG\n-----END RSA PRIVATE KEY-----\n";
        let identity = ClientIdentity::new(certificate.to_vec().into(), private_key.to_vec().into());

        assert!(identity.load().await.is_err());
    }
}
