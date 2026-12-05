//! Single-owner cancellation and bounded reads for browser file transfers.

use crate::epoch::{Epoch, Generation};
use std::io;

pub(super) struct FileTransfer<T> {
    epoch: Epoch,
    task: Option<T>,
}

impl<T> FileTransfer<T> {
    pub(super) const fn new() -> Self {
        Self {
            epoch: Epoch::new(),
            task: None,
        }
    }

    pub(super) fn cancel(&mut self) {
        self.task = None;
    }

    pub(super) fn begin(&mut self) -> io::Result<Generation> {
        self.epoch.advance()
    }

    pub(super) fn attach(&mut self, task: T) {
        self.task = Some(task);
    }

    pub(super) fn finish(&mut self, generation: Generation) -> bool {
        self.epoch.accepts(generation) && self.task.take().is_some()
    }
}

pub(super) trait ChunkReader {
    async fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize>;
    fn position(&self) -> u64;
}

pub(super) async fn read_payload(
    file: &mut impl ChunkReader,
    expected: usize,
    chunk_capacity: usize,
) -> io::Result<Box<[u8]>> {
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(expected)
        .map_err(|_| io::Error::other("browser file payload allocation failed"))?;
    bytes.resize(expected, 0);
    let mut offset = 0;
    while offset < expected {
        let request = (expected - offset).min(chunk_capacity);
        let count = file.read(&mut bytes[offset..offset + request]).await?;
        if count == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "browser file ended before its declared size",
            ));
        }
        if count > request {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "browser file reader returned more bytes than requested",
            ));
        }
        offset += count;
    }
    let expected_position = u64::try_from(expected).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "browser file payload size cannot be represented",
        )
    })?;
    if file.position() != expected_position {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "browser file reader position disagrees with its declared size",
        ));
    }
    Ok(bytes.into_boxed_slice())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::future::Future;
    use std::task::{Context, Poll, Waker};

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = std::pin::pin!(future);
        match future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            Poll::Ready(value) => value,
            Poll::Pending => panic!("the in-memory reader never waits"),
        }
    }

    struct Handle<'a>(&'a Cell<usize>);

    impl Drop for Handle<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn rejection_releases_task_and_ignores_late_completion() {
        let drops = Cell::new(0);
        let mut transfer = FileTransfer::new();
        let rejected = transfer.begin().expect("start read");
        transfer.attach(Handle(&drops));

        transfer.cancel();
        assert_eq!(drops.get(), 1);
        assert!(!transfer.finish(rejected));

        let replacement = transfer.begin().expect("start replacement");
        transfer.attach(Handle(&drops));
        assert!(!transfer.finish(rejected));
        assert_eq!(drops.get(), 1);
        assert!(transfer.finish(replacement));
        assert_eq!(drops.get(), 2);
        assert!(!transfer.finish(replacement));
    }

    struct MemoryReader<'a> {
        remaining: &'a [u8],
        position: usize,
        requests: Vec<(*const u8, usize)>,
    }

    impl<'a> MemoryReader<'a> {
        fn new(bytes: &'a [u8]) -> Self {
            Self {
                remaining: bytes,
                position: 0,
                requests: Vec::new(),
            }
        }
    }

    impl ChunkReader for MemoryReader<'_> {
        async fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.requests.push((buffer.as_ptr(), buffer.len()));
            let count = buffer.len().min(self.remaining.len()).min(3);
            let (chunk, remaining) = self.remaining.split_at(count);
            buffer[..count].copy_from_slice(chunk);
            self.remaining = remaining;
            self.position += count;
            Ok(count)
        }

        fn position(&self) -> u64 {
            u64::try_from(self.position).expect("in-memory fixture position fits u64")
        }
    }

    #[test]
    fn short_reads_fill_one_payload_in_order() {
        let original = b"0123456789";
        let mut reader = MemoryReader::new(original);
        let payload = ready(read_payload(&mut reader, original.len(), 4)).expect("exact payload");
        assert_eq!(payload.as_ref(), original);
        assert_eq!(
            reader.requests,
            vec![
                (payload.as_ptr(), 4),
                (payload.as_ptr().wrapping_add(3), 4),
                (payload.as_ptr().wrapping_add(6), 4),
                (payload.as_ptr().wrapping_add(9), 1),
            ],
        );
    }

    #[test]
    fn zero_length_requires_no_read_and_premature_end_has_no_payload() {
        let mut empty = MemoryReader::new(b"");
        let payload = ready(read_payload(&mut empty, 0, 4)).expect("empty payload");
        assert!(payload.is_empty() && empty.requests.is_empty());

        let mut truncated = MemoryReader::new(b"123");
        let error =
            ready(read_payload(&mut truncated, 4, 4)).expect_err("premature end is an error");
        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    }
}
