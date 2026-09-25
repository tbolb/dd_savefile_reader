use anyhow::Result;
use anyhow::anyhow;
use flate2::read::ZlibDecoder;
use std::io::Read;

const MAX_BLOCKS: usize = 30;
const MAX_DECOMPRESSED_SIZE: usize = 25 * 1024 * 1024;
const MAX_TOTAL_SIZE: usize = 25 * 1024 * 1024; // 25 MB total (100 blocks * 256KB)

pub fn decompress_all_zlib_blocks(data: &[u8]) -> Result<Vec<u8>> {
    const MAGIC_BYTES: [&[u8]; 4] = [&[0x78, 0x9C], &[0x78, 0x01], &[0x78, 0xDA], &[0x78, 0x5E]];

    let mut blocks: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut total_decompressed = 0;

    for magic in MAGIC_BYTES {
        let mut offset = 0;
        while let Some(idx) = data[offset..].windows(2).position(|w| w == magic) {
            if blocks.len() >= MAX_BLOCKS {
                return Err(anyhow!("Too many blocks found (max: {})", MAX_BLOCKS));
            }

            let absolute_idx = offset + idx;
            let decoder = ZlibDecoder::new(&data[absolute_idx..]);
            let mut out = Vec::new();

            if decoder
                .take(MAX_DECOMPRESSED_SIZE as u64)
                .read_to_end(&mut out)
                .is_ok()
            {
                total_decompressed += out.len();
                if total_decompressed > MAX_TOTAL_SIZE {
                    return Err(anyhow!(
                        "Total decompressed size exceeds limit ({})",
                        MAX_TOTAL_SIZE
                    ));
                }
                blocks.push((absolute_idx, out));
            }
            offset = absolute_idx + 1;
        }
    }

    blocks.sort_by_key(|(offset, _)| *offset);
    Ok(blocks.into_iter().flat_map(|(_, data)| data).collect())
}
