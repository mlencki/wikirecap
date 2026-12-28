use std::{
    io::{self, Cursor, Read},
    ops::Range,
    sync::mpsc::{Receiver, sync_channel},
    thread::{self, JoinHandle},
    time::Duration,
};

use anyhow::{Context, Result};
use backon::{BlockingRetryable, ExponentialBuilder};
use jiff::{Timestamp, fmt::rfc2822::DateTimeParser};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ureq::{
    Agent, Body,
    http::{Response, StatusCode},
};

/// When the server asks for a longer wait, the download fails instead of asking again too early.
const MAX_WAIT: Duration = Duration::from_mins(10);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteFile {
    pub url: String,
    pub bytes: u64,
    pub last_modified: Option<String>,
}

/// The content of a [`RemoteFile`], downloaded by several threads but read in order.
pub struct Download {
    workers: Vec<Receiver<Result<Vec<u8>>>>,
    threads: Vec<JoinHandle<()>>,
    next_worker: usize,
    chunk: Cursor<Vec<u8>>,
    remaining: u64,
}

#[derive(Debug, Error)]
pub(crate) enum Failure {
    #[error("the server answered {status}{}", describe_wait(*.retry_after))]
    Status { status: StatusCode, retry_after: Option<Duration> },
    #[error("the connection failed: {0}")]
    Connection(#[from] ureq::Error),
    #[error("the server sent an incomplete chunk")]
    Incomplete,
    #[error("the server does not give the file size")]
    NoSize,
    #[error("the server sent a different part of the file than requested")]
    WrongRange,
    #[error("the file changed on the server during the download")]
    Changed,
}

/// Wikimedia's policy asks for a way to reach whoever runs the client.
#[must_use]
pub fn agent(contact: Option<&str>) -> Agent {
    let contact = contact.unwrap_or("personal open-data project");
    Agent::config_builder()
        .user_agent(format!("wikirecap-pipeline/{} ({contact})", env!("CARGO_PKG_VERSION")))
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(30)))
        .timeout_recv_response(Some(Duration::from_secs(60)))
        .timeout_per_read(Some(Duration::from_secs(60)))
        .timeout_recv_body(Some(Duration::from_secs(600)))
        .build()
        .new_agent()
}

impl RemoteFile {
    /// `None` when the server says that there is no such file.
    pub fn find_if_exists(agent: &Agent, url: &str) -> Result<Option<Self>> {
        match Self::look_up(agent, url) {
            Err(Failure::Status { status: StatusCode::NOT_FOUND, .. }) => Ok(None),
            file => file.map(Some).with_context(|| format!("cannot find {url}")),
        }
    }

    fn look_up(agent: &Agent, url: &str) -> Result<Self, Failure> {
        let response = with_retries(|| check(agent.head(url).call()))?;
        let size = header(&response, "content-length").and_then(|text| text.parse().ok());
        let last_modified = header(&response, "last-modified").map(str::to_owned);
        Ok(Self { url: url.to_owned(), bytes: size.ok_or(Failure::NoSize)?, last_modified })
    }

    /// Splits the file into chunks that the workers fetch in turns. Each worker holds
    /// at most one finished chunk, so memory use does not depend on the file size.
    #[must_use]
    pub fn open(&self, agent: &Agent, connections: usize, chunk_size: usize) -> Download {
        let (mut workers, mut threads) = (Vec::new(), Vec::new());
        for worker in 0..connections {
            let (sender, receiver) = sync_channel(0);
            let (agent, file) = (agent.clone(), self.clone());
            threads.push(thread::spawn(move || {
                let starts = (0..file.bytes).step_by(chunk_size).skip(worker).step_by(connections);
                for start in starts {
                    let end = file.bytes.min(start + chunk_size as u64);
                    let chunk = file.fetch(&agent, start..end);
                    let failed = chunk.is_err();
                    let reader_is_gone = sender.send(chunk).is_err();
                    if failed || reader_is_gone {
                        return;
                    }
                }
            }));
            workers.push(receiver);
        }
        Download { workers, threads, next_worker: 0, chunk: Cursor::default(), remaining: self.bytes }
    }

    fn fetch(&self, agent: &Agent, part: Range<u64>) -> Result<Vec<u8>> {
        let (first, last, size) = (part.start, part.end - 1, part.end - part.start);
        let range = format!("bytes={first}-{last}");
        let content_range = format!("bytes {first}-{last}/{}", self.bytes);
        let fetch = || {
            let mut response = check(agent.get(&self.url).header("Range", &range).call())?;
            if header(&response, "last-modified") != self.last_modified.as_deref() {
                return Err(Failure::Changed);
            }
            if header(&response, "content-range") != Some(&content_range) {
                return Err(Failure::WrongRange);
            }
            let chunk = response.body_mut().with_config().limit(size).read_to_vec()?;
            if chunk.len() as u64 != size {
                return Err(Failure::Incomplete);
            }
            Ok(chunk)
        };
        with_retries(fetch).with_context(|| format!("cannot download {} ({range})", self.url))
    }
}

impl Read for Download {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.remaining == 0 {
            return Ok(0);
        }
        if self.chunk.position() == self.chunk.get_ref().len() as u64 {
            let Ok(chunk) = self.workers[self.next_worker].recv() else {
                return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "a download thread stopped early"));
            };
            self.chunk = Cursor::new(chunk.map_err(io::Error::other)?);
            self.next_worker = (self.next_worker + 1) % self.workers.len();
        }
        let count = self.chunk.read(buffer)?;
        self.remaining -= count as u64;
        Ok(count)
    }
}

/// Waits until every connection is closed. Otherwise the next download could open more of them than
/// Wikimedia allows. A worker that is trying a chunk again finishes its tries first.
impl Drop for Download {
    fn drop(&mut self) {
        // A worker stops when nobody takes its chunk.
        self.workers.clear();
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

impl Failure {
    fn is_temporary(&self) -> bool {
        match self {
            Self::Status { status, retry_after } => {
                let is_busy = *status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error();
                is_busy && retry_after.is_none_or(|wanted| wanted <= MAX_WAIT)
            }
            // Neither a wrong address nor a certificate that is not trusted gets better by itself.
            Self::Connection(ureq::Error::BadUri(_) | ureq::Error::Tls(_) | ureq::Error::Rustls(_))
            | Self::NoSize
            | Self::WrongRange
            | Self::Changed => false,
            Self::Connection(_) | Self::Incomplete => true,
        }
    }
}

pub(crate) fn check(result: Result<Response<Body>, ureq::Error>) -> Result<Response<Body>, Failure> {
    let response = result?;
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let retry_after =
        header(&response, "retry-after").and_then(|text| parse_retry_after(text, Timestamp::now()));
    Err(Failure::Status { status, retry_after })
}

/// The header holds either seconds or a date.
fn parse_retry_after(text: &str, now: Timestamp) -> Option<Duration> {
    if let Ok(seconds) = text.parse() {
        return Some(Duration::from_secs(seconds));
    }
    let date = DateTimeParser::new().parse_timestamp(text).ok()?;
    // Negative for a date that has passed.
    Some(Duration::try_from(date.duration_since(now)).unwrap_or_default())
}

/// Keeps trying for about half an hour, so that a long run survives a lost connection.
pub(crate) fn with_retries<T>(operation: impl FnMut() -> Result<T, Failure>) -> Result<T, Failure> {
    let pauses = ExponentialBuilder::default()
        .with_min_delay(Duration::from_secs(1))
        .with_max_delay(Duration::from_mins(5))
        .with_max_times(14)
        .with_jitter();
    operation
        .retry(pauses)
        .when(Failure::is_temporary)
        .notify(|failure, pause| {
            eprintln!("{failure}; trying again");
            // The pause itself follows after this; wait here for whatever the server wants on top.
            if let Failure::Status { retry_after: Some(wanted), .. } = failure {
                thread::sleep(wanted.saturating_sub(pause));
            }
        })
        .call()
}

fn describe_wait(retry_after: Option<Duration>) -> String {
    retry_after.map_or(String::new(), |wanted| format!(" and asks to wait {} seconds", wanted.as_secs()))
}

fn header<'a>(response: &'a Response<Body>, name: &str) -> Option<&'a str> {
    response.headers().get(name)?.to_str().ok()
}

#[cfg(test)]
mod tests {
    use std::{
        sync::{
            Arc,
            atomic::{AtomicBool, AtomicUsize, Ordering},
        },
        time::Instant,
    };

    use tiny_http::{Method, Server};

    use super::*;

    const CONTENT: &str = "Cat, Dog and Emu";
    const MODIFIED: &str = "Last-Modified: Tue, 01 Dec 2026 11:16:00 GMT";
    const RANGE: &str = "Content-Range: bytes 0-15/16";

    /// How the server answers a request for a part of the file: status, headers and body.
    type Answer = (u16, &'static [&'static str], &'static str);

    const GOOD: Answer = (206, &[MODIFIED, RANGE], CONTENT);

    /// Downloads a file of one chunk from a server that gives these answers one after another; the last one is
    /// repeated. Returns the content or the error, and how many times the chunk was asked for.
    fn download(answers: &'static [Answer]) -> (Result<String, String>, usize) {
        let server = Server::http("127.0.0.1:0").unwrap();
        let url = format!("http://{}/file", server.server_addr());
        let requests = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&requests);
        thread::spawn(move || {
            for request in server.incoming_requests() {
                let (status, headers, body) = if *request.method() == Method::Head {
                    (200, &[MODIFIED][..], CONTENT)
                } else {
                    answers[counter.fetch_add(1, Ordering::SeqCst).min(answers.len() - 1)]
                };
                let mut response = tiny_http::Response::from_string(body).with_status_code(status);
                for line in headers {
                    response = response.with_header(line.parse::<tiny_http::Header>().unwrap());
                }
                // The client may hang up on a wrong answer.
                let _ = request.respond(response);
            }
        });
        let agent = agent(None);
        let file = RemoteFile::find_if_exists(&agent, &url).unwrap().unwrap();
        let mut content = String::new();
        let result = file.open(&agent, 1, 1000).read_to_string(&mut content);
        // The cause is behind the message about the file.
        let result = result.map(|_| content).map_err(|error| format!("{:?}", error.get_ref().unwrap()));
        (result, requests.load(Ordering::SeqCst))
    }

    #[test]
    fn a_wrong_answer_is_refused_at_once() {
        let changed: &[Answer] = &[(206, &["Last-Modified: Wed, 02 Dec 2026 11:16:00 GMT", RANGE], CONTENT)];
        let whole_file: &[Answer] = &[(200, &[MODIFIED], CONTENT)];
        let long_wait: &[Answer] = &[(429, &["Retry-After: 3600"], ""), GOOD];
        for (answers, cause) in [
            (changed, "the file changed on the server"),
            (whole_file, "a different part of the file"),
            (long_wait, "asks to wait 3600 seconds"),
        ] {
            let (result, requests) = download(answers);
            let error = result.unwrap_err();
            assert!(error.contains(cause), "{error}");
            assert_eq!(requests, 1, "{cause}");
        }
    }

    #[test]
    fn a_chunk_that_is_too_short_is_asked_for_again() {
        let (result, requests) = download(&[(206, &[MODIFIED, RANGE], "Cat, Dog"), GOOD]);
        assert_eq!((result.as_deref(), requests), (Ok(CONTENT), 2));
    }

    #[test]
    fn waits_as_many_seconds_as_the_server_asks_for() {
        let started = Instant::now();
        let (result, requests) = download(&[(429, &["Retry-After: 4"], ""), GOOD]);
        assert_eq!((result.as_deref(), requests), (Ok(CONTENT), 2));
        // Without the header the pause is at most two seconds.
        assert!(started.elapsed() >= Duration::from_secs(4), "asked again after {:?}", started.elapsed());
    }

    #[test]
    fn a_stopped_worker_is_not_the_end_of_the_file() {
        let (sender, receiver) = sync_channel(1);
        sender.send(Ok(b"abc".to_vec())).unwrap();
        drop(sender);
        let mut download = Download {
            workers: vec![receiver],
            threads: Vec::new(),
            next_worker: 0,
            chunk: Cursor::default(),
            remaining: 5,
        };
        let mut content = Vec::new();
        let error = download.read_to_end(&mut content).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
        assert_eq!(content, b"abc");
    }

    #[test]
    fn a_dropped_download_has_no_connections_left() {
        let (sender, receiver) = sync_channel(0);
        let is_closed = Arc::new(AtomicBool::new(false));
        let closed = Arc::clone(&is_closed);
        let worker = thread::spawn(move || {
            assert!(sender.send(Ok(b"abc".to_vec())).is_err(), "nobody reads");
            thread::sleep(Duration::from_millis(50)); // closing takes a moment
            closed.store(true, Ordering::SeqCst);
        });
        drop(Download {
            workers: vec![receiver],
            threads: vec![worker],
            next_worker: 0,
            chunk: Cursor::default(),
            remaining: 5,
        });
        assert!(is_closed.load(Ordering::SeqCst));
    }

    #[test]
    fn the_server_says_how_long_to_wait() {
        let now = "2026-12-01T11:16:00Z".parse().unwrap();
        for (text, seconds) in [
            ("120", Some(120)),
            ("Tue, 01 Dec 2026 11:18:00 GMT", Some(120)),
            ("Tue, 01 Dec 2026 11:15:00 GMT", Some(0)),
            ("soon", None),
        ] {
            assert_eq!(parse_retry_after(text, now), seconds.map(Duration::from_secs), "{text}");
        }
    }

    #[test]
    fn a_wait_above_the_limit_ends_the_attempts() {
        let busy = |retry_after| Failure::Status { status: StatusCode::TOO_MANY_REQUESTS, retry_after };
        assert!(busy(None).is_temporary());
        assert!(busy(Some(MAX_WAIT)).is_temporary());
        assert!(!busy(Some(MAX_WAIT + Duration::from_secs(1))).is_temporary());
    }

    #[test]
    fn a_wrong_address_is_not_tried_again() {
        assert!(!Failure::from(ureq::Error::BadUri("Cat".into())).is_temporary());
        assert!(Failure::from(ureq::Error::ConnectionFailed).is_temporary());
    }
}
