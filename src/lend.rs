//! Borrowing the input method from the typing service that other apps ship. It holds the place for
//! as long as they run, and lends it on request: see its `proto.rs`. One JSON object per line each
//! way.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use text_insert::{Outcome, Report, Why};

/// How long the service gets to let go.
const LIMIT: Duration = Duration::from_millis(150);

/// The service stands aside until this is dropped, from when it has answered.
pub struct Loan(#[allow(dead_code)] UnixStream);

/// Asks a running service, and never starts one. `None`: there is none, or it cannot lend. A service
/// that is late may still let go, so the loan is kept then too: otherwise it would want its place back
/// from a panel that has just got it.
pub fn ask() -> Option<Loan> {
    let socket = socket().filter(|s| s.exists())?;
    let asked = Instant::now();
    let (stream, answer) = ask_at(socket).ok()?;
    let ms = asked.elapsed().as_secs_f64() * 1000.0;
    let (lent, loan) = match answer {
        Some(true) => ("lent", Some(Loan(stream))),
        Some(false) => ("did not lend", None),
        None => ("has not answered about", Some(Loan(stream))),
    };
    cosmic_ext_log::debug!("lend", "the typing service {lent} its place, {ms:.1} ms");
    loan
}

/// Inserts `text` once more, with the place borrowed, when `report` says that another input method
/// holds it. When that is not the typing service, the report stays as it is.
pub fn retry(report: Report, text: &str, may_send: impl Fn() -> bool) -> Report {
    if report.outcome != Outcome::NotInserted(Why::Unavailable) {
        return report;
    }
    match ask() {
        Some(_loan) => text_insert::insert(text, may_send),
        None => report,
    }
}

fn socket() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("COSMIC_EXT_TYPING_SOCKET") {
        return Some(path.into());
    }
    let dir = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
    let display = std::env::var("WAYLAND_DISPLAY").unwrap_or_default();
    let display = display.rsplit('/').next().unwrap_or_default();
    Some(dir.join(format!("cosmic-ext-typing.{display}.sock")))
}

/// The connection, and whether the service lent its place. `None`: no answer within `LIMIT`.
fn ask_at(path: PathBuf) -> io::Result<(UnixStream, Option<bool>)> {
    let end = Instant::now() + LIMIT;
    let mut stream = UnixStream::connect(path)?;
    stream.write_all(b"{\"n\":1,\"do\":\"lend\",\"on\":true}\n")?;
    let mut lines = BufReader::new(stream.try_clone()?);
    loop {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok((stream, None));
        }
        stream.set_read_timeout(Some(left))?;
        let mut line = String::new();
        match lines.read_line(&mut line) {
            Ok(0) => return Ok((stream, Some(false))),
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok((stream, None)),
            Err(e) => return Err(e),
        }
        let line: serde_json::Value = serde_json::from_str(&line)?;
        if line["is"] == "answer" && line["n"] == 1 {
            return Ok((stream, Some(line["outcome"] == "done")));
        }
    }
}
