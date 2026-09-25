use anyhow::{Context, Result, bail};
use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use std::io::{Read, Write};

// Fixed `.dun` header layout; the block table (one entry per block) follows it.
const UNCOMPRESSED_SIZE_OFFSET: usize = 0x08;
const SIZE_AFTER_CRC_OFFSET: usize = 0x0c;
const CRC_OFFSET: usize = 0x10;
/// The CRC covers everything from here to the end of the file.
const CRC_START: usize = 0x14;
const BLOCK_SIZE_OFFSET: usize = 0x18;
const COMPRESSED_SIZE_OFFSET: usize = 0x1c;
const UNCOMPRESSED_SIZE_COPY_OFFSET: usize = 0x20;
const HEADER_SIZE: usize = 0x24;
/// Compressed length then uncompressed length, both `u32`.
const BLOCK_ENTRY_SIZE: usize = 8;

/// Real saves are a few MiB; this bounds allocations driven by untrusted headers.
const MAX_UNCOMPRESSED_SIZE: usize = 64 * 1024 * 1024;

const CRC_POLY: u32 = 0x04C1_1DB7;
const CRC_TABLE: [u32; 256] = crc_table();

const fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < table.len() {
        let mut remainder = (i as u32) << 24;
        let mut bit = 0;
        while bit < 8 {
            remainder = if remainder & 0x8000_0000 != 0 {
                (remainder << 1) ^ CRC_POLY
            } else {
                remainder << 1
            };
            bit += 1;
        }
        table[i] = remainder;
        i += 1;
    }
    table
}

/// CRC-32/BZIP2 (init/xorout `0xFFFFFFFF`, not reflected).
fn crc32(data: &[u8]) -> u32 {
    let mut sum: u32 = 0xFFFF_FFFF;
    for &byte in data {
        sum = (sum << 8) ^ CRC_TABLE[((byte as u32) ^ (sum >> 24)) as usize];
    }
    !sum
}

fn u32_at(buf: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(buf[offset..offset + 4].try_into().unwrap())
}

fn put_u32(buf: &mut [u8], offset: usize, value: usize) -> Result<()> {
    let value = u32::try_from(value).context("value does not fit the .dun header")?;
    buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

/// The fixed `.dun` header, kept so re-encoding preserves the fields we don't interpret.
#[derive(Debug, Clone)]
pub struct DunContainer {
    header: [u8; HEADER_SIZE],
}

/// Splits a `.dun` file into its header, decompressed payload and the bytes
/// after the declared compressed data (`trailing`, usually empty).
pub fn decompress(data: &[u8]) -> Result<(DunContainer, Vec<u8>, Vec<u8>)> {
    if data.len() < HEADER_SIZE {
        bail!("file too small to be a .dun save ({} bytes)", data.len());
    }

    let header: [u8; HEADER_SIZE] = data[..HEADER_SIZE].try_into().unwrap();
    let expected_crc = u32_at(&header, CRC_OFFSET);
    let actual_crc = crc32(&data[CRC_START..]);
    if expected_crc != actual_crc {
        bail!("save CRC mismatch: header {expected_crc:#010x}, computed {actual_crc:#010x}");
    }

    let total_uncompressed = u32_at(&header, UNCOMPRESSED_SIZE_OFFSET) as usize;
    let block_size = u32_at(&header, BLOCK_SIZE_OFFSET) as usize;
    let total_compressed = u32_at(&header, COMPRESSED_SIZE_OFFSET) as usize;

    if block_size == 0 {
        bail!("block size is zero");
    }
    if total_uncompressed > MAX_UNCOMPRESSED_SIZE {
        bail!("declared uncompressed size {total_uncompressed} exceeds {MAX_UNCOMPRESSED_SIZE}");
    }

    let block_count = total_uncompressed.div_ceil(block_size);
    let data_end = block_count
        .checked_mul(BLOCK_ENTRY_SIZE)
        .and_then(|table| table.checked_add(HEADER_SIZE))
        .and_then(|table_end| table_end.checked_add(total_compressed))
        .filter(|&end| end <= data.len())
        .with_context(|| {
            format!("declared block table and compressed data ({total_compressed} bytes) extend past end of file")
        })?;
    let table_end = HEADER_SIZE + block_count * BLOCK_ENTRY_SIZE;

    let mut out = Vec::with_capacity(total_uncompressed);
    let mut offset = table_end;
    for i in 0..block_count {
        let entry = HEADER_SIZE + i * BLOCK_ENTRY_SIZE;
        let compressed_len = u32_at(data, entry) as usize;
        let uncompressed_len = u32_at(data, entry + 4) as usize;

        let end = offset
            .checked_add(compressed_len)
            .filter(|&end| end <= data_end)
            .with_context(|| format!("block {i} extends past the declared compressed data"))?;
        if uncompressed_len > block_size {
            bail!(
                "block {i} declares {uncompressed_len} bytes, more than the block size {block_size}"
            );
        }

        let before = out.len();
        ZlibDecoder::new(&data[offset..end])
            .take(uncompressed_len as u64)
            .read_to_end(&mut out)
            .with_context(|| format!("failed to decompress block {i}"))?;

        let got = out.len() - before;
        if got != uncompressed_len {
            bail!("block {i} decompressed to {got} bytes, expected {uncompressed_len}");
        }

        offset = end;
    }

    if out.len() != total_uncompressed {
        bail!(
            "blocks decompressed to {} bytes, header declares {total_uncompressed}",
            out.len()
        );
    }

    let trailing = data[data_end..].to_vec();
    Ok((DunContainer { header }, out, trailing))
}

/// Rebuilds a `.dun` file from a payload, preserving the header and the
/// original block size, and recomputing sizes and the CRC.
pub fn compress(container: &DunContainer, payload: &[u8], trailing: &[u8]) -> Result<Vec<u8>> {
    let block_size = u32_at(&container.header, BLOCK_SIZE_OFFSET) as usize;
    let block_count = payload.len().div_ceil(block_size);

    let mut compressed_blocks = Vec::with_capacity(block_count);
    for chunk in payload.chunks(block_size) {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(chunk)?;
        compressed_blocks.push((chunk.len(), encoder.finish()?));
    }

    let total_compressed: usize = compressed_blocks.iter().map(|(_, c)| c.len()).sum();
    let file_size =
        HEADER_SIZE + block_count * BLOCK_ENTRY_SIZE + total_compressed + trailing.len();

    let mut header = container.header;
    put_u32(&mut header, UNCOMPRESSED_SIZE_OFFSET, payload.len())?;
    put_u32(&mut header, SIZE_AFTER_CRC_OFFSET, file_size - CRC_START)?;
    put_u32(&mut header, COMPRESSED_SIZE_OFFSET, total_compressed)?;
    put_u32(&mut header, UNCOMPRESSED_SIZE_COPY_OFFSET, payload.len())?;

    let mut out = Vec::with_capacity(file_size);
    out.extend_from_slice(&header);
    for (uncompressed_len, chunk) in &compressed_blocks {
        out.extend_from_slice(&(chunk.len() as u32).to_le_bytes());
        out.extend_from_slice(&(*uncompressed_len as u32).to_le_bytes());
    }
    for (_, chunk) in &compressed_blocks {
        out.extend_from_slice(chunk);
    }
    out.extend_from_slice(trailing);

    let crc = crc32(&out[CRC_START..]);
    out[CRC_OFFSET..CRC_OFFSET + 4].copy_from_slice(&crc.to_le_bytes());

    Ok(out)
}
