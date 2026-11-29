#![cfg(feature = "rustls-tls")]

use std::sync::Arc;

use rustls::{
    client::{
        danger::{ServerCertVerified, ServerCertVerifier},
        WebPkiServerVerifier,
    },
    pki_types::{pem::PemObject, CertificateDer, ServerName},
    CertificateError, ClientConfig, Error as RustlsError, RootCertStore,
};

use tokio_rustls::TlsConnector;

use crate::{io::Endpoint, Result, SslOpts, TlsError};

impl SslOpts {
    async fn load_root_certs(&self) -> crate::Result<Vec<CertificateDer<'static>>> {
        let mut output = Vec::new();

        for root_cert in self.root_certs() {
            let root_cert_data = root_cert.read().await?;
            let mut seen = false;
            for cert in CertificateDer::pem_slice_iter(strip_bom(&root_cert_data)) {
                seen = true;
                output.push(cert.map_err(|error| crate::Error::Other(Box::new(error)))?);
            }

            if !seen && !root_cert_data.is_empty() {
                output.push(CertificateDer::from(root_cert_data.into_owned()));
            }
        }

        Ok(output)
    }
}

/// Strip one leading UTF-8 byte-order mark, if present. PEM is ASCII text and a
/// mark glued to the first `-----BEGIN` line would hide the first certificate.
fn strip_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opts::PathOrBuf;

    #[tokio::test]
    async fn root_loader_keeps_pem_chains() {
        let pem = b"-----BEGIN CERTIFICATE-----\nAQID\n-----END CERTIFICATE-----\n\
            -----BEGIN CERTIFICATE-----\nBAUG\n-----END CERTIFICATE-----\n";
        let options = SslOpts::default().with_root_certs(vec![PathOrBuf::from(pem.as_slice())]);

        let certificates = options.load_root_certs().await.unwrap();
        assert_eq!(certificates.len(), 2);
        assert_eq!(certificates[0].as_ref(), &[1, 2, 3]);
        assert_eq!(certificates[1].as_ref(), &[4, 5, 6]);
    }

    #[tokio::test]
    async fn root_loader_accepts_a_bom_prefixed_certificate() {
        let pem = b"\xEF\xBB\xBF-----BEGIN CERTIFICATE-----\nAQID\n-----END CERTIFICATE-----\n";
        let options = SslOpts::default().with_root_certs(vec![PathOrBuf::from(pem.as_slice())]);

        let certificates = options.load_root_certs().await.unwrap();
        assert_eq!(certificates.len(), 1);
        assert_eq!(certificates[0].as_ref(), &[1, 2, 3]);
    }

    #[tokio::test]
    async fn root_loader_accepts_a_bom_prefixed_certificate_bundle() {
        let pem = b"\xEF\xBB\xBF-----BEGIN CERTIFICATE-----\nAQID\n-----END CERTIFICATE-----\n\
            -----BEGIN CERTIFICATE-----\nBAUG\n-----END CERTIFICATE-----\n";
        let options = SslOpts::default().with_root_certs(vec![PathOrBuf::from(pem.as_slice())]);

        let certificates = options.load_root_certs().await.unwrap();
        assert_eq!(certificates.len(), 2);
        assert_eq!(certificates[0].as_ref(), &[1, 2, 3]);
        assert_eq!(certificates[1].as_ref(), &[4, 5, 6]);
    }

    #[tokio::test]
    async fn root_loader_keeps_der_fallback() {
        let der = vec![1, 2, 3];
        let options = SslOpts::default().with_root_certs(vec![PathOrBuf::from(der)]);

        let certificates = options.load_root_certs().await.unwrap();
        assert_eq!(certificates.len(), 1);
        assert_eq!(certificates[0].as_ref(), &[1, 2, 3]);
    }

    #[tokio::test]
    async fn root_loader_fails_closed_on_malformed_pem() {
        let malformed = b"-----BEGIN CERTIFICATE-----\nnot-base64!\n";
        let options =
            SslOpts::default().with_root_certs(vec![PathOrBuf::from(malformed.as_slice())]);

        assert!(options.load_root_certs().await.is_err());
    }

    #[test]
    fn domain_skip_recognizes_only_typed_name_mismatches() {
        assert!(certificate_name_mismatch(&RustlsError::InvalidCertificate(
            CertificateError::NotValidForName
        )));
        assert!(!certificate_name_mismatch(&RustlsError::InvalidCertificate(
            CertificateError::UnknownIssuer
        )));
        assert!(!certificate_name_mismatch(&RustlsError::General(
            "NotValidForName".to_string()
        )));
    }
}

impl Endpoint {
    pub async fn make_secure(&mut self, domain: String, ssl_opts: SslOpts) -> Result<()> {
        #[cfg(unix)]
        if self.is_socket() {
            // won't secure socket connection
            return Ok(());
        }

        let user_roots = ssl_opts.load_root_certs().await?;
        let mut root_store = RootCertStore::empty();
        // Caller-supplied roots replace the public root set. Combining the two
        // sets would make a custom CA option less restrictive than requested.
        if user_roots.is_empty() {
            root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().map(|x| x.to_owned()));
        }

        for cert in user_roots {
            root_store.add(cert)?;
        }

        let config_builder = ClientConfig::builder().with_root_certificates(root_store.clone());

        let mut config = if let Some(identity) = ssl_opts.client_identity() {
            let (cert_chain, priv_key) = identity.load().await?;
            config_builder.with_client_auth_cert(cert_chain, priv_key)?
        } else {
            config_builder.with_no_client_auth()
        };

        let server_name = ServerName::try_from(domain.as_str())
            .map_err(|_| webpki::InvalidDnsNameError)?
            .to_owned();
        let mut dangerous = config.dangerous();
        let web_pki_verifier = WebPkiServerVerifier::builder(Arc::new(root_store))
            .build()
            .map_err(TlsError::from)?;
        let dangerous_verifier = DangerousVerifier::new(
            ssl_opts.accept_invalid_certs(),
            ssl_opts.skip_domain_validation(),
            web_pki_verifier,
        );
        dangerous.set_certificate_verifier(Arc::new(dangerous_verifier));

        *self = match self {
            Endpoint::Plain(ref mut stream) => {
                let stream = stream.take().unwrap();

                let client_config = Arc::new(config);
                let tls_connector = TlsConnector::from(client_config);
                let connection = tls_connector.connect(server_name, stream).await?;

                Endpoint::Secure(connection)
            }
            Endpoint::Secure(_) => unreachable!(),
            #[cfg(unix)]
            Endpoint::Socket(_) => unreachable!(),
        };

        Ok(())
    }
}

#[derive(Debug)]
struct DangerousVerifier {
    accept_invalid_certs: bool,
    skip_domain_validation: bool,
    verifier: Arc<WebPkiServerVerifier>,
}

impl DangerousVerifier {
    fn new(
        accept_invalid_certs: bool,
        skip_domain_validation: bool,
        verifier: Arc<WebPkiServerVerifier>,
    ) -> Self {
        Self {
            accept_invalid_certs,
            skip_domain_validation,
            verifier,
        }
    }
}

impl ServerCertVerifier for DangerousVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &rustls::pki_types::ServerName<'_>,
        ocsp_response: &[u8],
        now: rustls::pki_types::UnixTime,
    ) -> std::prelude::v1::Result<ServerCertVerified, rustls::Error> {
        if self.accept_invalid_certs {
            Ok(ServerCertVerified::assertion())
        } else {
            match self.verifier.verify_server_cert(
                end_entity,
                intermediates,
                server_name,
                ocsp_response,
                now,
            ) {
                Ok(assertion) => Ok(assertion),
                Err(ref error)
                    if self.skip_domain_validation && certificate_name_mismatch(error) =>
                {
                    Ok(ServerCertVerified::assertion())
                }
                Err(e) => Err(e),
            }
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> std::prelude::v1::Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error>
    {
        self.verifier.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> std::prelude::v1::Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error>
    {
        self.verifier.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.verifier.supported_verify_schemes()
    }
}

fn certificate_name_mismatch(error: &RustlsError) -> bool {
    matches!(
        error,
        RustlsError::InvalidCertificate(CertificateError::NotValidForName)
            | RustlsError::InvalidCertificate(CertificateError::NotValidForNameContext { .. })
    )
}
