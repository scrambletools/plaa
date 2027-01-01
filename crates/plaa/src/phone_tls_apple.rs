//! The phone page's TLS, by Apple's Security framework.

use std::io;
use std::net::TcpStream;
use std::path::Path;

use core_foundation::base::{CFAllocatorRef, TCFType};
use core_foundation::data::CFData;
use core_foundation::dictionary::CFDictionary;
use core_foundation::error::CFError;
use core_foundation::string::CFString;
use rcgen::{CertificateParams, KeyIdMethod, PublicKeyData, SerialNumber, SigningKey};
use security_framework::certificate::SecCertificate;
use security_framework::identity::SecIdentity;
use security_framework::key::{Algorithm, GenerateKeyOptions, KeyType, SecKey};
use security_framework::random::SecRandom;
use security_framework::secure_transport::{
    HandshakeError, SslConnectionType, SslContext, SslProtocol, SslProtocolSide, SslStream,
};
use security_framework_sys::base::{SecCertificateRef, SecIdentityRef, SecKeyRef};
use security_framework_sys::item::{
    kSecAttrKeyClass, kSecAttrKeyClassPrivate, kSecAttrKeyType, kSecAttrKeyTypeECSECPrimeRandom,
};
use security_framework_sys::key::SecKeyCreateWithData;

use crate::phone::{certificate_names, keep_certificate};

pub(crate) type Tls = SslStream<TcpStream>;
pub(crate) type Identity = SecIdentity;

/// The certificate in `dir` when it names every one of `names`, or a new
/// self-signed one for them, kept there for next time.
pub(crate) fn identity(dir: &Path, names: &[String]) -> Result<Identity, String> {
    const CERT: &str = "apple-cert.der";
    const KEY: &str = "apple-key.x963";
    let (names, same) = certificate_names(dir, names);
    if same
        && let (Ok(cert), Ok(key)) = (std::fs::read(dir.join(CERT)), std::fs::read(dir.join(KEY)))
        && let Ok(identity) = join(&cert, &private_key(&key)?)
    {
        return Ok(identity);
    }
    let made = SecKey::new(
        GenerateKeyOptions::default()
            .set_key_type(KeyType::ec_sec_prime_random())
            .set_size_in_bits(256),
    )
    .map_err(|err| err.to_string())?;
    let key = made
        .external_representation()
        .ok_or("the new key could not be read")?;
    let private = private_key(&key)?;
    let cert = self_signed(names.clone(), private.clone())?;
    let identity = join(&cert, &private)?;
    keep_certificate(dir, &names, (CERT, &cert), (KEY, &key))?;
    Ok(identity)
}

struct Signer {
    private: SecKey,
    public: Vec<u8>,
}

impl PublicKeyData for Signer {
    fn der_bytes(&self) -> &[u8] {
        &self.public
    }

    fn algorithm(&self) -> &'static rcgen::SignatureAlgorithm {
        &rcgen::PKCS_ECDSA_P256_SHA256
    }
}

impl SigningKey for Signer {
    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, rcgen::Error> {
        self.private
            .create_signature(Algorithm::ECDSASignatureMessageX962SHA256, message)
            .map_err(|_| rcgen::Error::RemoteKeyError)
    }
}

fn self_signed(names: Vec<String>, private: SecKey) -> Result<Vec<u8>, String> {
    let public = private
        .public_key()
        .and_then(|key| key.external_representation())
        .ok_or("the new key has no public half")?
        .to_vec();
    let mut serial = [0; 16];
    let mut key_id = [0; 20];
    if !random(&mut serial) || !random(&mut key_id) {
        return Err("no random numbers from the system".to_owned());
    }
    serial[0] &= 0x7f;
    let mut params = CertificateParams::new(names).map_err(|err| err.to_string())?;
    params.serial_number = Some(SerialNumber::from_slice(&serial));
    params.key_identifier_method = KeyIdMethod::PreSpecified(key_id.to_vec());
    let made = params
        .self_signed(&Signer { private, public })
        .map_err(|err| err.to_string())?;
    Ok(made.der().to_vec())
}

#[allow(unsafe_code)]
fn private_key(bytes: &[u8]) -> Result<SecKey, String> {
    let data = CFData::from_buffer(bytes);
    let mut error = std::ptr::null_mut();
    // SAFETY: the constants are the framework's own, `data` and `attributes`
    // outlive the call, and what it returns is ours to release.
    unsafe {
        let attributes = CFDictionary::from_CFType_pairs(&[
            (
                CFString::wrap_under_get_rule(kSecAttrKeyType),
                CFString::wrap_under_get_rule(kSecAttrKeyTypeECSECPrimeRandom),
            ),
            (
                CFString::wrap_under_get_rule(kSecAttrKeyClass),
                CFString::wrap_under_get_rule(kSecAttrKeyClassPrivate),
            ),
        ]);
        let key = SecKeyCreateWithData(
            data.as_concrete_TypeRef(),
            attributes.as_concrete_TypeRef(),
            &raw mut error,
        );
        if !key.is_null() {
            return Ok(SecKey::wrap_under_create_rule(key));
        }
        if error.is_null() {
            return Err("the key could not be used".to_owned());
        }
        Err(CFError::wrap_under_create_rule(error).to_string())
    }
}

#[allow(unsafe_code)]
fn join(cert: &[u8], key: &SecKey) -> Result<SecIdentity, String> {
    #[link(name = "Security", kind = "framework")]
    unsafe extern "C" {
        fn SecIdentityCreate(
            allocator: CFAllocatorRef,
            certificate: SecCertificateRef,
            key: SecKeyRef,
        ) -> SecIdentityRef;
    }
    let cert = SecCertificate::from_der(cert).map_err(|err| err.to_string())?;
    // SAFETY: both references outlive the call, and what it returns is ours
    // to release.
    unsafe {
        let identity = SecIdentityCreate(
            std::ptr::null(),
            cert.as_concrete_TypeRef(),
            key.as_concrete_TypeRef(),
        );
        if identity.is_null() {
            return Err("the certificate and its key do not match".to_owned());
        }
        Ok(SecIdentity::wrap_under_create_rule(identity))
    }
}

pub(crate) fn accept(stream: TcpStream, identity: &Identity) -> io::Result<Tls> {
    let mut context = SslContext::new(SslProtocolSide::SERVER, SslConnectionType::STREAM)
        .map_err(io::Error::other)?;
    context
        .set_certificate(identity, &[])
        .and_then(|()| context.set_protocol_version_min(SslProtocol::TLS12))
        .map_err(io::Error::other)?;
    context.handshake(stream).map_err(|error| match error {
        HandshakeError::Failure(error) => io::Error::other(error),
        HandshakeError::Interrupted(_) => io::ErrorKind::TimedOut.into(),
    })
}

pub(crate) fn close(stream: &mut Tls) -> io::Result<()> {
    stream.close()
}

pub(crate) fn random(bytes: &mut [u8]) -> bool {
    SecRandom::default().copy_bytes(bytes).is_ok()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use security_framework::secure_transport::ClientBuilder;

    pub(crate) fn connect(socket: TcpStream) -> impl io::Read + io::Write {
        ClientBuilder::new()
            .danger_accept_invalid_certs(true)
            .danger_accept_invalid_hostnames(true)
            .handshake("localhost", socket)
            .unwrap()
    }

    #[test]
    fn the_certificate_is_kept_until_a_new_name_comes() {
        let dir = tempfile::tempdir().unwrap();
        let der = |names: &[&str]| {
            let names: Vec<String> = names.iter().map(|&name| name.to_owned()).collect();
            let identity = identity(dir.path(), &names).unwrap();
            identity.certificate().unwrap().to_der()
        };
        let first = der(&["localhost", "10.0.0.2"]);
        assert_eq!(der(&["localhost"]), first);
        assert_ne!(der(&["10.0.0.3"]), first);
    }
}
