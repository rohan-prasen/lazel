use std::io::{self, BufRead, BufReader, Read, Write};
use std::thread::{self, JoinHandle};

use crate::cache::{CapturedLogs, LOG_LIMIT};

const RECORD_LIMIT: u64 = 8192;

#[derive(Default)]
pub(super) struct StreamCapture {
    pub bytes: Vec<u8>,
    pub truncated: bool,
}

impl StreamCapture {
    fn push(&mut self, chunk: &[u8]) {
        if self.bytes.len() >= LOG_LIMIT {
            if !chunk.is_empty() {
                self.truncated = true;
            }
            return;
        }
        let remaining = LOG_LIMIT - self.bytes.len();
        if chunk.len() <= remaining {
            self.bytes.extend_from_slice(chunk);
        } else {
            self.bytes.extend_from_slice(&chunk[..remaining]);
            self.truncated = true;
        }
    }
}

pub(super) type Reader = JoinHandle<io::Result<StreamCapture>>;

pub(super) fn start(
    name: &str,
    input: impl Read + Send + 'static,
    stderr: bool,
    labeled: bool,
    capture: bool,
) -> io::Result<Reader> {
    let label = format!("[{name}] ");
    thread::Builder::new().spawn(move || {
        let mut captured = StreamCapture::default();
        if labeled {
            let mut input = BufReader::new(input);
            let mut record = Vec::with_capacity(RECORD_LIMIT as usize);
            loop {
                record.clear();
                if input
                    .by_ref()
                    .take(RECORD_LIMIT)
                    .read_until(b'\n', &mut record)?
                    == 0
                {
                    return Ok(captured);
                }
                if capture {
                    captured.push(&record);
                }
                if stderr {
                    write_record(io::stderr().lock(), &label, &record)?;
                } else {
                    write_record(io::stdout().lock(), &label, &record)?;
                }
            }
        } else {
            let mut input = input;
            let mut buffer = [0u8; 8192];
            loop {
                let count = input.read(&mut buffer)?;
                if count == 0 {
                    return Ok(captured);
                }
                let chunk = &buffer[..count];
                if capture {
                    captured.push(chunk);
                }
                if stderr {
                    let mut out = io::stderr().lock();
                    out.write_all(chunk)?;
                    out.flush()?;
                } else {
                    let mut out = io::stdout().lock();
                    out.write_all(chunk)?;
                    out.flush()?;
                }
            }
        }
    })
}

pub(super) fn replay(name: &str, logs: &CapturedLogs, labeled: bool) -> io::Result<()> {
    if !logs.stdout.is_empty() {
        replay_stream(name, &logs.stdout, false, labeled)?;
    }
    if !logs.stderr.is_empty() {
        replay_stream(name, &logs.stderr, true, labeled)?;
    }
    if logs.stdout_truncated || logs.stderr_truncated {
        eprintln!("lazel: cached output for {name} was truncated at {LOG_LIMIT} bytes");
    }
    Ok(())
}

fn replay_stream(name: &str, bytes: &[u8], stderr: bool, labeled: bool) -> io::Result<()> {
    if !labeled {
        if stderr {
            let mut out = io::stderr().lock();
            out.write_all(bytes)?;
            out.flush()?;
        } else {
            let mut out = io::stdout().lock();
            out.write_all(bytes)?;
            out.flush()?;
        }
        return Ok(());
    }
    let label = format!("[{name}] ");
    let mut cursor = bytes;
    while !cursor.is_empty() {
        let limit = cursor.len().min(RECORD_LIMIT as usize);
        let split = cursor[..limit]
            .iter()
            .position(|&byte| byte == b'\n')
            .map_or(limit, |pos| pos + 1);
        let record = &cursor[..split];
        if stderr {
            write_record(io::stderr().lock(), &label, record)?;
        } else {
            write_record(io::stdout().lock(), &label, record)?;
        }
        cursor = &cursor[split..];
    }
    Ok(())
}

fn write_record(mut output: impl Write, label: &str, record: &[u8]) -> io::Result<()> {
    output.write_all(label.as_bytes())?;
    output.write_all(record)?;
    if !record.ends_with(b"\n") {
        output.write_all(b"\n")?;
    }
    Ok(())
}

pub(super) fn finish(readers: Vec<Reader>) -> io::Result<Option<CapturedLogs>> {
    let mut captures = Vec::with_capacity(readers.len());
    let mut first_error = None;
    for reader in readers {
        match reader
            .join()
            .unwrap_or_else(|_| Err(io::Error::other("task output reader panicked")))
        {
            Ok(capture) => captures.push(capture),
            Err(error) => {
                first_error.get_or_insert(error);
            }
        }
    }
    if let Some(error) = first_error {
        return Err(error);
    }
    if captures.len() == 2 {
        let mut iter = captures.into_iter();
        let stdout = iter.next().unwrap_or_default();
        let stderr = iter.next().unwrap_or_default();
        Ok(Some(CapturedLogs {
            stdout: stdout.bytes,
            stdout_truncated: stdout.truncated,
            stderr: stderr.bytes,
            stderr_truncated: stderr.truncated,
        }))
    } else {
        Ok(None)
    }
}
