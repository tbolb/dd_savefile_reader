use std::fs;

use anyhow::Result;
use savefile_dumper::decompress_all_zlib_blocks;
use savefile_dumper::get_save_info;

fn main() -> Result<()> {
    let savefile_bytes = include_bytes!("./../DunDefHeroes.dun");

    let decompressed: Vec<_> = decompress_all_zlib_blocks(savefile_bytes)
        .into_iter()
        .flatten()
        .collect();

    let _ = fs::write("uncompressed_save", &decompressed);

    let savedata = get_save_info(&decompressed)?;

    println!("{:?}", savedata);

    Ok(())
}
