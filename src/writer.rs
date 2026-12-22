use std::io::{Result, Write};

/// A wrapper around [`Write`] that keeps track of the bytes written.
///
/// The main usage is the [`Writer::align_to`] method which allows explicitly
/// aligning the output buffer by adding padding bytes.
#[derive(Debug)]
pub struct Writer<W: Write> {
    inner: W,
    pos: usize,
}

impl<W: Write> Writer<W> {
    /// Creates a new [`Writer`] wrapping a [`Write`] type.
    pub fn new(writer: W) -> Self {
        Self {
            inner: writer,
            pos: 0,
        }
    }

    /// Returns the current position of this writer.
    ///
    /// The position of a [`Writer`] always starts at 0 and is independent of the
    /// underlying [`Write`] type.
    ///
    /// The position is incremented with every byte written.
    pub fn position(&self) -> usize {
        self.pos
    }

    /// Unwraps [`Writer`] into the inner [`Write`].
    pub fn into_inner(self) -> W {
        self.inner
    }

    /// Aligns the output buffer to `align` bytes and returns the number of
    /// padding bytes written.
    pub fn align_to(&mut self, align: usize) -> Result<usize> {
        if !align.is_power_of_two() {
            panic!("aligned_to: align is not a power-of-two");
        }

        const PADDING_BYTES: &[u8] = &[0; 16];

        let len = self.pos % align;
        let len = if len == 0 { return Ok(0) } else { align - len };

        for _ in 0..(len / PADDING_BYTES.len()) {
            self.write_all(PADDING_BYTES)?;
        }

        self.write_all(&PADDING_BYTES[..len % PADDING_BYTES.len()])?;
        Ok(len)
    }

    /// Explicitly aligns the output buffer to the alignment of `T` by writing the
    /// necessary amount of padding bytes.
    pub fn align_to_type<T>(&mut self) -> Result<usize> {
        self.align_to(core::mem::align_of::<T>())
    }
}

impl<W: Write> Write for Writer<W> {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        let written = self.inner.write(buf)?;
        self.pos += written;

        Ok(written)
    }

    fn flush(&mut self) -> Result<()> {
        self.inner.flush()
    }
}
