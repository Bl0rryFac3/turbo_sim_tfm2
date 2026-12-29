// The public build ID and the complete SHA-256 digest are still mandatory.
// Keep just one block resident, even for a large executable.
use std::io::{ErrorKind, Read};

pub(crate) const BLOCK: usize = 256 * 1024;
const CHANGED: &str = "The executable changed while it was being checked.";
const READ_ERROR: &str = "Could not read the game executable.";

pub(crate) fn stream(
    mut input: impl Read,
    mut remaining: usize,
    mut update: impl FnMut(&[u8]) -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    let mut block = vec![0; BLOCK];
    while remaining != 0 {
        let n = remaining.min(BLOCK);
        input.read_exact(&mut block[..n]).map_err(|err| {
            if err.kind() == ErrorKind::UnexpectedEof {
                CHANGED
            } else {
                READ_ERROR
            }
        })?;
        update(&block[..n])?;
        remaining -= n;
    }
    loop {
        return match input.read(&mut block[..1]) {
            Ok(0) => Ok(()),
            Ok(_) => Err(CHANGED),
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(_) => Err(READ_ERROR),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_all_bytes_in_order_and_reuses_one_buffer() {
        let bytes: Vec<_> = (0..BLOCK * 2 + 37).map(|i| (i % 251) as u8).collect();
        let mut blocks = Vec::new();
        let mut offset = 0;
        stream(&bytes[..], bytes.len(), |chunk| {
            assert_eq!(chunk, &bytes[offset..offset + chunk.len()]);
            offset += chunk.len();
            blocks.push((chunk.as_ptr(), chunk.len()));
            Ok(())
        })
        .unwrap();
        assert_eq!(offset, bytes.len());
        assert_eq!(blocks.len(), 3);
        assert!(blocks
            .iter()
            .all(|(ptr, n)| *ptr == blocks[0].0 && *n <= BLOCK));
    }

    #[test]
    fn rejects_truncated_or_growing_images_including_block_boundary() {
        for len in [1, BLOCK, BLOCK + 1] {
            let data = vec![0; len + 1];
            for actual in [len - 1, len + 1] {
                assert_eq!(stream(&data[..actual], len, |_| Ok(())), Err(CHANGED));
            }
            assert_eq!(stream(&data[..len], len, |_| Ok(())), Ok(()));
        }
    }

    #[test]
    fn fails_closed_on_hash_and_read_errors() {
        let mut count = 0;
        assert_eq!(
            stream(std::io::repeat(7), BLOCK * 3, |_| {
                count += 1;
                Err("hash error")
            }),
            Err("hash error")
        );
        assert_eq!(count, 1);
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(ErrorKind::PermissionDenied.into())
            }
        }
        assert_eq!(stream(Broken, 1, |_| Ok(())), Err(READ_ERROR));
        assert_eq!(stream(Broken, 0, |_| Ok(())), Err(READ_ERROR));
    }
}
