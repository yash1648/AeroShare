//! Chunking logic for file transfers.
//!
//! Files are split into 64 KiB chunks for transfer, with each chunk
//! independently verified and acknowledged.

use std::io;
use std::path::Path;

use tokio::fs::File;
use tokio::io::AsyncReadExt;

use super::protocol::CHUNK_SIZE;

/// A single chunk of file data.
#[derive(Debug, Clone)]
pub struct Chunk {
    pub index: u64,
    pub data: Vec<u8>,
}

impl Chunk {
    pub fn new(index: u64, data: Vec<u8>) -> Self {
        Self { index, data }
    }

    pub fn size(&self) -> usize {
        self.data.len()
    }
}

/// Read a file and return all chunks.
pub async fn chunk_file(path: &Path) -> io::Result<Vec<Chunk>> {
    let mut file = File::open(path).await?;
    let mut chunks = Vec::new();
    let mut index: u64 = 0;
    let mut buf = vec![0u8; CHUNK_SIZE as usize];

    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        let data = buf[..n].to_vec();
        chunks.push(Chunk::new(index, data));
        index += 1;
    }

    Ok(chunks)
}

/// Calculate the number of chunks for a file of `file_size` bytes.
pub fn total_chunks(file_size: u64) -> u64 {
    file_size.div_ceil(CHUNK_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_total_chunks() {
        assert_eq!(total_chunks(0), 0);
        assert_eq!(total_chunks(1), 1);
        assert_eq!(total_chunks(CHUNK_SIZE), 1);
        assert_eq!(total_chunks(CHUNK_SIZE + 1), 2);
        assert_eq!(total_chunks(CHUNK_SIZE * 10), 10);
    }
}
