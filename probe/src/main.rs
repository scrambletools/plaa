#![allow(dead_code)]
#[path = "../../crates/plaa/src/phone_tls_apple.rs"]
mod phone_tls;
mod phone {
    use std::path::Path;
    pub(crate) fn certificate_names(_: &Path, names: &[String]) -> (Vec<String>, bool) {
        (names.to_vec(), false)
    }
    pub(crate) fn keep_certificate(
        _: &Path,
        _: &[String],
        cert: (&str, &[u8]),
        _: (&str, &[u8]),
    ) -> Result<(), String> {
        std::fs::write("cert.der", cert.1).map_err(|e| e.to_string())
    }
}
use std::io::{Read, Write};
fn main() {
    let names = ["localhost".to_owned(), "127.0.0.1".to_owned()];
    let identity = phone_tls::identity(std::path::Path::new("."), &names).unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:8443").unwrap();
    println!("listening");
    for stream in listener.incoming() {
        let mut tls = match phone_tls::accept(stream.unwrap(), &identity) {
            Ok(tls) => tls,
            Err(error) => {
                println!("handshake: {error}");
                continue;
            }
        };
        let mut head = [0; 4096];
        let _ = tls.read(&mut head);
        let body = "over Apple's TLS";
        let _ = write!(
            tls,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = phone_tls::close(&mut tls);
    }
}
