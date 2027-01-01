//! The phone page's TLS, by rustls; on Apple's systems phone_tls_apple.rs.

use std::io::{self, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::Arc;

use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};

use crate::phone::{certificate_names, keep_certificate};

pub(crate) type Tls = StreamOwned<ServerConnection, TcpStream>;
pub(crate) type Identity = Arc<ServerConfig>;

/// The certificate in `dir` when it names every one of `names`, or a new
/// self-signed one for them, kept there for next time.
pub(crate) fn identity(dir: &Path, names: &[String]) -> Result<Identity, String> {
    let (cert, key) = certificate(dir, names)?;
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|err| err.to_string())?
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(cert)],
            PrivatePkcs8KeyDer::from(key).into(),
        )
        .map_err(|err| err.to_string())?;
    Ok(Arc::new(config))
}

fn certificate(dir: &Path, names: &[String]) -> Result<(Vec<u8>, Vec<u8>), String> {
    const CERT: &str = "cert.der";
    const KEY: &str = "key.der";
    let (names, same) = certificate_names(dir, names);
    if same
        && let (Ok(cert), Ok(key)) = (std::fs::read(dir.join(CERT)), std::fs::read(dir.join(KEY)))
    {
        return Ok((cert, key));
    }
    let made = rcgen::generate_simple_self_signed(names.clone()).map_err(|err| err.to_string())?;
    let cert = made.cert.der().to_vec();
    let key = made.signing_key.serialize_der();
    keep_certificate(dir, &names, (CERT, &cert), (KEY, &key))?;
    Ok((cert, key))
}

pub(crate) fn accept(stream: TcpStream, identity: &Identity) -> io::Result<Tls> {
    let connection = ServerConnection::new(Arc::clone(identity)).map_err(io::Error::other)?;
    Ok(StreamOwned::new(connection, stream))
}

pub(crate) fn close(stream: &mut Tls) -> io::Result<()> {
    stream.conn.send_close_notify();
    stream.flush()
}

pub(crate) fn random(bytes: &mut [u8]) -> bool {
    rustls::crypto::aws_lc_rs::default_provider()
        .secure_random
        .fill(bytes)
        .is_ok()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
    use rustls::pki_types::{ServerName, UnixTime};
    use rustls::{ClientConfig, ClientConnection, DigitallySignedStruct, SignatureScheme};

    #[derive(Debug)]
    struct TrustAll;

    impl ServerCertVerifier for TrustAll {
        fn verify_server_cert(
            &self,
            _: &CertificateDer<'_>,
            _: &[CertificateDer<'_>],
            _: &ServerName<'_>,
            _: &[u8],
            _: UnixTime,
        ) -> Result<ServerCertVerified, rustls::Error> {
            Ok(ServerCertVerified::assertion())
        }

        fn verify_tls12_signature(
            &self,
            _: &[u8],
            _: &CertificateDer<'_>,
            _: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Ok(HandshakeSignatureValid::assertion())
        }

        fn verify_tls13_signature(
            &self,
            _: &[u8],
            _: &CertificateDer<'_>,
            _: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Ok(HandshakeSignatureValid::assertion())
        }

        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            rustls::crypto::aws_lc_rs::default_provider()
                .signature_verification_algorithms
                .supported_schemes()
        }
    }

    pub(crate) fn connect(socket: TcpStream) -> impl io::Read + io::Write {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(TrustAll))
            .with_no_client_auth();
        let name = ServerName::try_from("localhost").unwrap();
        let connection = ClientConnection::new(Arc::new(config), name).unwrap();
        StreamOwned::new(connection, socket)
    }
}
