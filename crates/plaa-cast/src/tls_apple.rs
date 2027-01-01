use std::io;
use std::net::{SocketAddr, TcpStream};

use security_framework::secure_transport::{ClientBuilder, ClientHandshakeError, SslStream};

pub(crate) type Tls = SslStream<TcpStream>;

/// Takes the device's certificate, whatever signed it.
pub(crate) fn connect(address: SocketAddr, socket: TcpStream) -> io::Result<Tls> {
    ClientBuilder::new()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .use_sni(false)
        .handshake(&address.ip().to_string(), socket)
        .map_err(|error| match error {
            ClientHandshakeError::Failure(error) => io::Error::other(error),
            ClientHandshakeError::Interrupted(_) => io::ErrorKind::TimedOut.into(),
        })
}
