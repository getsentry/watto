use std::mem;

use watto::Pod;

#[test]
fn test_ref() {
    let num = u64::from_ne_bytes([0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7]);
    let bytes = num.as_bytes();
    assert_eq!(bytes, &[0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7]);
    assert_eq!(*u64::ref_from_bytes(bytes).unwrap(), num);

    // buffer too big
    let n = u32::ref_from_bytes(bytes);
    assert_eq!(n, None);
    // buffer not aligned
    let n = u32::ref_from_bytes(&bytes[1..]);
    assert_eq!(n, None);
}

#[test]
fn test_slice() {
    let num = u64::from_ne_bytes([0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7]);
    let bytes = num.as_bytes();
    let nums = u32::slice_from_bytes(bytes).unwrap();

    assert_eq!(nums.as_bytes(), &[0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7]);
    assert_eq!(nums.len(), 2);
    assert_eq!(nums[0], u32::from_ne_bytes([0x0, 0x1, 0x2, 0x3]));
    assert_eq!(nums[1], u32::from_ne_bytes([0x4, 0x5, 0x6, 0x7]));

    // buffer not a multiple of the element size
    let n = u32::slice_from_bytes(&bytes[..7]);
    assert_eq!(n, None);
    // buffer not aligned
    let n = u32::slice_from_bytes(&bytes[1..]);
    assert_eq!(n, None);
}

#[test]
fn test_ref_from_prefix() {
    let nums = [
        u64::from_ne_bytes([0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7]),
        u64::from_ne_bytes([0x8, 0x9, 0xa, 0xb, 0xc, 0xd, 0xe, 0xf]),
    ];
    let bytes = nums.as_bytes();
    let (num, rest) = u64::ref_from_prefix(bytes).unwrap();

    assert_eq!(num.as_bytes(), &[0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7]);

    assert_eq!(*num, nums[0]);

    assert_eq!(rest, &[0x8, 0x9, 0xa, 0xb, 0xc, 0xd, 0xe, 0xf]);

    // buffer not aligned
    let n = u64::ref_from_prefix(&bytes[1..]);
    assert_eq!(n, None);
}

#[test]
fn test_slice_from_prefix() {
    let nums = [
        u64::from_ne_bytes([0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7]),
        u64::from_ne_bytes([0x8, 0x9, 0xa, 0xb, 0xc, 0xd, 0xe, 0xf]),
    ];
    let bytes = nums.as_bytes();
    let (nums, rest) = u32::slice_from_prefix(bytes, 2).unwrap();

    assert_eq!(nums.as_bytes(), &[0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7]);

    assert_eq!(nums.len(), 2);
    assert_eq!(nums[0], u32::from_ne_bytes([0x0, 0x1, 0x2, 0x3]));
    assert_eq!(nums[1], u32::from_ne_bytes([0x4, 0x5, 0x6, 0x7]));

    assert_eq!(rest, &[0x8, 0x9, 0xa, 0xb, 0xc, 0xd, 0xe, 0xf]);

    // buffer not aligned
    let n = u32::slice_from_prefix(&bytes[1..], 2);
    assert_eq!(n, None);
}

#[test]
fn test_align_to() {
    let num = u64::from_ne_bytes([0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7]);
    let bytes = num.as_bytes();
    let (num, bytes) = u16::ref_from_prefix(bytes).unwrap();

    assert_eq!(*num, u16::from_ne_bytes([0x0, 0x1]));

    let (_, bytes) = watto::align_to(bytes, mem::size_of::<u32>()).unwrap();

    let (nums, bytes) = u32::slice_from_prefix(bytes, 1).unwrap();

    assert_eq!(nums, &[u32::from_ne_bytes([0x4, 0x5, 0x6, 0x7])]);

    assert_eq!(bytes, &[]);
}

#[cfg(feature = "writer")]
mod writer_tests {
    use std::io::{self, Write};

    use super::*;

    #[test]
    fn test_writer() {
        let mut writer = watto::Writer::new(vec![]);

        let num = u16::from_ne_bytes([0x0, 0x1]);
        writer.write_all(num.as_bytes()).unwrap();

        writer.align_to(mem::align_of::<u32>()).unwrap();

        let nums = &[
            u32::from_ne_bytes([0x2, 0x3, 0x4, 0x5]),
            u32::from_ne_bytes([0x6, 0x7, 0x8, 0x9]),
        ];
        writer.write_all(nums.as_bytes()).unwrap();

        assert_eq!(writer.align_to(32).unwrap(), 20);

        let buffer = writer.into_inner();

        assert_eq!(
            buffer,
            &[
                0x0, 0x1, 0x0, 0x0, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x8, 0x9, 0x0, 0x0, 0x0, 0x0,
                0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0
            ]
        )
    }

    #[test]
    fn test_align_to_short_writes() {
        struct ShortWriter(Vec<u8>);

        impl Write for ShortWriter {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.0.write(&buf[..buf.len().min(8)])
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let mut writer = watto::Writer::new(ShortWriter(Vec::new()));
        writer.write_all(&[1]).unwrap();

        assert_eq!(writer.align_to(256).unwrap(), 255);
        assert_eq!(writer.align_to(256).unwrap(), 0);
        assert_eq!(writer.into_inner().0.len(), 256);
    }

    #[test]
    fn test_align_to_write_zero() {
        let mut buffer = [0; 24];
        let mut writer = watto::Writer::new(&mut buffer[..]);
        writer.write_all(&[1; 16]).unwrap();

        let err = writer.align_to(32).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::WriteZero);
    }
}

#[cfg(feature = "offset_set")]
mod offset_set_tests {
    use watto::{OffsetSet, Pod};

    #[test]
    fn test_offset_set() {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr(C)]
        struct CommitHash([u8; 20]);
        unsafe impl Pod for CommitHash {}

        let sha_1 = CommitHash([1; 20]);
        let sha_2 = CommitHash([2; 20]);
        let sha_3 = CommitHash([3; 20]);

        let mut table = OffsetSet::new();

        let offset_empty = table.insert(&[]);
        let offset_12 = table.insert(&[sha_1, sha_2]);
        let offset_23 = table.insert(&[sha_2, sha_3]);

        assert_eq!(table.insert(&[sha_1, sha_2]), offset_12);

        let buffer = table.as_bytes();
        let read_empty = OffsetSet::<CommitHash>::read(buffer, offset_empty).unwrap();
        let read_12 = OffsetSet::<CommitHash>::read(buffer, offset_12).unwrap();
        let read_23 = OffsetSet::<CommitHash>::read(buffer, offset_23).unwrap();
        assert_eq!(read_empty, &[]);
        assert_eq!(read_12, &[sha_1, sha_2]);
        assert_eq!(read_23, &[sha_2, sha_3]);

        // re-create the table using a serialized buffer
        let mut table = OffsetSet::<CommitHash>::from_bytes(buffer).unwrap();

        assert_eq!(table.insert(&[sha_1, sha_2]), offset_12);

        let string_bytes = table.as_bytes();
        let read_12 = OffsetSet::<CommitHash>::read(string_bytes, offset_12).unwrap();
        let read_23 = OffsetSet::<CommitHash>::read(string_bytes, offset_23).unwrap();
        assert_eq!(read_12, &[sha_1, sha_2]);
        assert_eq!(read_23, &[sha_2, sha_3]);
    }
}

#[cfg(feature = "strings")]
mod string_tests {
    use watto::StringTable;

    #[test]
    fn test_string_table() {
        let mut string_table = StringTable::new();

        let offset_empty = string_table.insert("");
        let offset_abc = string_table.insert("abc");
        let offset_def = string_table.insert("def");

        assert_eq!(string_table.insert("abc"), offset_abc);

        let string_bytes = string_table.as_bytes();
        let read_empty = StringTable::read(string_bytes, offset_empty).unwrap();
        let read_abc = StringTable::read(string_bytes, offset_abc).unwrap();
        let read_def = StringTable::read(string_bytes, offset_def).unwrap();
        assert_eq!(read_empty, "");
        assert_eq!(read_abc, "abc");
        assert_eq!(read_def, "def");

        // re-create the table using a serialized buffer
        let mut string_table = StringTable::from_bytes(string_bytes).unwrap();

        assert_eq!(string_table.insert("abc"), offset_abc);

        let string_bytes = string_table.as_bytes();
        let read_abc = StringTable::read(string_bytes, offset_abc).unwrap();
        let read_def = StringTable::read(string_bytes, offset_def).unwrap();
        assert_eq!(read_abc, "abc");
        assert_eq!(read_def, "def");
    }
}

#[cfg(feature = "offset_set")]
mod offset_set_overflow_tests {
    use watto::{OffsetSet, ReadOffsetSetError};

    #[test]
    fn test_offset_set_read_len_overflow() {
        // LEB128 encoding of `u64::MAX`: an entry claiming a length this large
        // must be rejected as out of bounds instead of overflowing the span
        // computation.
        let buffer = [0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01];
        assert!(matches!(
            OffsetSet::<u8>::read(&buffer, 0),
            Err(ReadOffsetSetError::OutOfBounds)
        ));
        // The same crafted length must also be rejected for wider element
        // types, where it overflows the element-count multiplication instead.
        assert!(matches!(
            OffsetSet::<u32>::read(&buffer, 0),
            Err(ReadOffsetSetError::OutOfBounds)
        ));
        // A moderate length that simply exceeds the buffer must keep failing
        // cleanly.
        assert!(matches!(
            OffsetSet::<u8>::read(&[0x64], 0),
            Err(ReadOffsetSetError::OutOfBounds)
        ));
    }
}

#[cfg(feature = "strings")]
mod string_overflow_tests {
    use watto::{ReadStringError, StringTable};

    #[test]
    fn test_string_table_read_len_overflow() {
        // A crafted string length near `usize::MAX` (LEB128 of `u64::MAX`)
        // must be rejected instead of overflowing (issue #22).
        let buffer = [0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01];
        assert!(matches!(
            StringTable::read(&buffer, 0),
            Err(ReadStringError::OutOfBounds)
        ));
    }
}
