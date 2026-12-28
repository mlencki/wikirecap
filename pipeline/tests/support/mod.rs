//! A tiny stand-in for dumps.wikimedia.org that understands HTTP ranges.

use std::{
    collections::HashMap,
    io::{Read, Write},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

use flate2::{Compression, write::GzEncoder};
use tiny_http::{Header, Request, Response};
use wikirecap_pipeline::wiki::Wiki;

pub fn wiki(code: &str) -> Wiki {
    code.parse().unwrap()
}

pub fn wikis(codes: &[&str]) -> Vec<Wiki> {
    codes.iter().copied().map(wiki).collect()
}

pub type Files = HashMap<String, Vec<u8>>;

pub struct Server {
    pub url: String,
    pub requests: Arc<AtomicUsize>,
}

/// Serves `files`. The first `failures` range requests are answered with 503.
pub fn serve(files: Files, mut failures: usize) -> Server {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let url = format!("http://{}", server.server_addr());
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&requests);
    thread::spawn(move || {
        for request in server.incoming_requests() {
            counter.fetch_add(1, Ordering::SeqCst);
            let range = requested_range(&request);
            let response = match files.get(request.url()) {
                None => Response::from_data([]).with_status_code(404),
                Some(_) if range.is_some() && failures > 0 => {
                    failures -= 1;
                    Response::from_data([]).with_status_code(503).with_header(header("Retry-After: 0"))
                }
                Some(file) => match range {
                    None => Response::from_data(file.clone()),
                    Some((from, to)) => Response::from_data(&file[from..=to])
                        .with_status_code(206)
                        .with_header(header(&format!("Content-Range: bytes {from}-{to}/{}", file.len()))),
                },
            };
            // The client may stop reading early, which is fine.
            let _ =
                request.respond(response.with_header(header("Last-Modified: Tue, 01 Dec 2026 11:16:00 GMT")));
        }
    });
    Server { url, requests }
}

fn requested_range(request: &Request) -> Option<(usize, usize)> {
    let range = request.headers().iter().find(|header| header.field.equiv("Range"))?;
    let (from, to) = range.value.as_str().strip_prefix("bytes=")?.split_once('-')?;
    Some((from.parse().unwrap(), to.parse().unwrap()))
}

fn header(line: &str) -> Header {
    line.parse().unwrap()
}

pub fn gzip(text: &(impl AsRef<[u8]> + ?Sized)) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(text.as_ref()).unwrap();
    encoder.finish().unwrap()
}

pub fn bzip2(text: &(impl AsRef<[u8]> + ?Sized)) -> Vec<u8> {
    let mut child = Command::new("lbzip2").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(text.as_ref()).unwrap();
    let mut packed = Vec::new();
    child.stdout.take().unwrap().read_to_end(&mut packed).unwrap();
    assert!(child.wait().unwrap().success());
    packed
}
