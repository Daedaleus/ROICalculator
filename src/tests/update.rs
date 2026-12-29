use std::io::{Read, Write};
use std::net::TcpListener;

use super::*;

fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

#[test]
fn versions_are_compared_by_number() {
    assert!(version("0.10.0") > version("v0.9.9"));
    assert!(version("1.0.0") > version("0.99.0"));
    assert_eq!(version("v0.5.0"), version("0.5.0"));
    assert_eq!(version("v0.5.0").to_string(), "0.5.0");
    for text in ["", "0.5", "0.5.0.1", "0.5.x", "latest"] {
        assert_eq!(Version::parse(text), None, "{text}");
    }
}

#[test]
fn this_version_is_known() {
    assert_eq!(Version::current().to_string(), env!("CARGO_PKG_VERSION"));
}

/// Answers one request on this computer; returns the address and the request.
fn server(answer: &'static str) -> (String, std::thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/releases/latest", listener.local_addr().unwrap());
    let request = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut buffer = [0; 1024];
        while !request.ends_with(b"\r\n\r\n") {
            let count = stream.read(&mut buffer).unwrap();
            request.extend_from_slice(&buffer[..count]);
        }
        stream.write_all(answer.as_bytes()).unwrap();
        String::from_utf8(request).unwrap()
    });
    (address, request)
}

#[test]
fn the_version_is_read_from_the_redirect() {
    let (address, request) = server(
        "HTTP/1.1 302 Found\r\nLocation: https://example.org/releases/tag/v1.2.3\r\n\
         Content-Length: 0\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(latest_at(&address).unwrap(), version("1.2.3"));
    let request = request.join().unwrap().to_lowercase();
    assert!(request.starts_with("head /releases/latest"), "{request}");
    assert!(request.contains("user-agent: roicalc\r\n"), "{request}");
}

#[test]
fn other_answers_are_errors() {
    let (address, _) = server("HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let error = latest_at(&address).unwrap_err();
    assert!(matches!(error, UpdateError::UnknownAnswer(None)));

    let (address, _) =
        server("HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let error = latest_at(&address).unwrap_err();
    assert!(matches!(error, UpdateError::Unreachable(_)));
}
