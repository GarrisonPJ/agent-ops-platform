//! Bounded line framing and output byte accounting for child processes.
//!
//! `Worker::supervise_attempt` wraps Environment stdout in `CountingReader` and
//! frames it with `BoundedJsonlReader`. A line never buffers more than
//! `MAX_LINE_BYTES + 1` bytes, and a partial line survives a cancelled
//! `select!` turn. Read `lib.rs` (`supervise_attempt`) next.

use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};

use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncRead, ReadBuf};
#[cfg(test)]
use tokio::io::{AsyncReadExt, BufReader};

use crate::MAX_LINE_BYTES;

pub(crate) struct CountingReader<R> {
    inner: R,
    total: Arc<AtomicUsize>,
    overflow: Arc<AtomicBool>,
    max_output_bytes: usize,
}

impl<R> CountingReader<R> {
    pub(crate) fn new(
        inner: R,
        total: Arc<AtomicUsize>,
        overflow: Arc<AtomicBool>,
        max_output_bytes: usize,
    ) -> Self {
        Self {
            inner,
            total,
            overflow,
            max_output_bytes,
        }
    }
}

impl<R: AsyncRead + Unpin> AsyncRead for CountingReader<R> {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        read_buf: &mut ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        let before = read_buf.filled().len();
        let result = std::pin::Pin::new(&mut self.inner).poll_read(cx, read_buf);
        if let std::task::Poll::Ready(Ok(())) = &result {
            let bytes = read_buf.filled().len().saturating_sub(before);
            if bytes > 0 {
                record_output_bytes(&self.total, &self.overflow, bytes, self.max_output_bytes);
            }
        }
        result
    }
}

pub(crate) fn record_output_bytes(
    total: &AtomicUsize,
    overflow: &AtomicBool,
    bytes: usize,
    max_output_bytes: usize,
) -> bool {
    let cap = max_output_bytes.saturating_add(1);
    let mut current = total.load(Ordering::Relaxed);
    loop {
        let next = current.saturating_add(bytes).min(cap);
        match total.compare_exchange_weak(current, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => {
                let exceeded = next > max_output_bytes;
                if exceeded {
                    overflow.store(true, Ordering::Relaxed);
                }
                return exceeded;
            }
            Err(actual) => current = actual,
        }
    }
}

pub(crate) enum EnvironmentLine {
    Eof,
    FragmentEof(usize),
    Line(usize),
    TooLong(usize),
}

#[derive(Default)]
pub(crate) struct BoundedJsonlReader {
    pub(crate) partial: Vec<u8>,
    line: Vec<u8>,
    #[cfg(test)]
    pub(crate) prefix_consumed: Option<Arc<tokio::sync::Notify>>,
}

impl BoundedJsonlReader {
    pub(crate) fn as_slice(&self) -> &[u8] {
        &self.line
    }

    pub(crate) async fn read_line<R: AsyncBufRead + Unpin>(
        &mut self,
        reader: &mut R,
    ) -> std::io::Result<EnvironmentLine> {
        self.line.clear();
        loop {
            let available = reader.fill_buf().await?;
            if available.is_empty() {
                if self.partial.is_empty() {
                    return Ok(EnvironmentLine::Eof);
                }
                let bytes = self.partial.len();
                self.line = std::mem::take(&mut self.partial);
                return Ok(EnvironmentLine::FragmentEof(bytes));
            }

            let newline = available.iter().position(|byte| *byte == b'\n');
            let requested = newline.map_or(available.len(), |index| index + 1);
            if self.partial.len().saturating_add(requested) > MAX_LINE_BYTES {
                let remaining = MAX_LINE_BYTES + 1 - self.partial.len();
                let consumed = remaining.min(available.len());
                self.partial.extend_from_slice(&available[..consumed]);
                reader.consume(consumed);
                let bytes = self.partial.len();
                self.line = std::mem::take(&mut self.partial);
                return Ok(EnvironmentLine::TooLong(bytes));
            }

            self.partial.extend_from_slice(&available[..requested]);
            reader.consume(requested);
            #[cfg(test)]
            if newline.is_none() {
                if let Some(probe) = &self.prefix_consumed {
                    probe.notify_one();
                }
            }
            if newline.is_some() {
                self.line = std::mem::take(&mut self.partial);
                return Ok(EnvironmentLine::Line(self.line.len()));
            }
        }
    }
}

#[cfg(test)]
pub(crate) enum LineRead {
    Eof,
    Line(usize),
    TooLong(usize),
}

#[cfg(test)]
pub(crate) async fn read_bounded_line<R: AsyncRead + Unpin>(
    reader: &mut BufReader<R>,
    buffer: &mut Vec<u8>,
) -> std::io::Result<LineRead> {
    let bytes = (&mut *reader)
        .take((MAX_LINE_BYTES + 1) as u64)
        .read_until(b'\n', buffer)
        .await?;
    if bytes == 0 {
        Ok(LineRead::Eof)
    } else if bytes > MAX_LINE_BYTES {
        Ok(LineRead::TooLong(bytes))
    } else {
        Ok(LineRead::Line(bytes))
    }
}
