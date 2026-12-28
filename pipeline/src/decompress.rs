use std::{
    io::{self, BufRead, BufReader, Read},
    process::{Child, ChildStdout, Command, Stdio},
    thread::{self, JoinHandle},
};

use anyhow::{Context, Result};
use flate2::bufread::MultiGzDecoder;

const BUFFER_SIZE: usize = 1 << 20;

pub fn gzip(packed: impl Read) -> impl BufRead {
    let packed = BufReader::with_capacity(BUFFER_SIZE, packed);
    BufReader::with_capacity(BUFFER_SIZE, MultiGzDecoder::new(packed))
}

/// Uses the `lbzip2` program, because unpacking on one core is slower than the download.
pub fn bzip2(mut packed: impl Read + Send + 'static) -> Result<impl BufRead> {
    let mut child = Command::new("lbzip2")
        .args(["--decompress", "--stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("cannot start lbzip2; is it installed?")?;
    let mut input = child.stdin.take().context("lbzip2 has no input")?;
    let output = child.stdout.take().context("lbzip2 has no output")?;
    // Needs its own thread: lbzip2 stops taking input while nobody reads its output.
    let feeder = thread::spawn(move || io::copy(&mut packed, &mut input));
    let unpacked = Lbzip2 { child, output, feeder: Some(feeder) };
    Ok(BufReader::with_capacity(BUFFER_SIZE, unpacked))
}

struct Lbzip2 {
    child: Child,
    output: ChildStdout,
    feeder: Option<JoinHandle<io::Result<u64>>>,
}

impl Lbzip2 {
    /// The output ends in the same way after a success and after a failure.
    fn check_result(&mut self, feeder: JoinHandle<io::Result<u64>>) -> io::Result<()> {
        let status = self.child.wait()?;
        let fed = feeder.join().map_err(|_| io::Error::other("the thread feeding lbzip2 panicked"))?;
        // A broken pipe only says that lbzip2 has quit, and its status says more.
        if fed.as_ref().is_err_and(|error| error.kind() != io::ErrorKind::BrokenPipe) {
            return fed.map(drop);
        }
        if !status.success() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("lbzip2 failed: {status}")));
        }
        fed.map(drop)
    }
}

impl Read for Lbzip2 {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = self.output.read(buffer)?;
        if count == 0
            && !buffer.is_empty()
            && let Some(feeder) = self.feeder.take()
        {
            self.check_result(feeder)?;
        }
        Ok(count)
    }
}

impl Drop for Lbzip2 {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        // The thread owns the download, whose connections must be closed before the next one starts.
        if let Some(feeder) = self.feeder.take() {
            let _ = feeder.join();
        }
    }
}
