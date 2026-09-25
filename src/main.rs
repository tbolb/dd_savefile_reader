use std::fs;
use std::io::{Cursor, Seek, SeekFrom};

use anyhow::Result;
use anyhow::anyhow;
use savefile_dumper::read_i32;
use savefile_dumper::read_string;
use savefile_dumper::{EquipmentInfo, decompress_all_zlib_blocks};
use savefile_dumper::{HeroInfo, OptionsInfo};

fn main() -> Result<()> {
    let savefile_bytes = include_bytes!("./../DunDefHeroes.dun");

    let decompressed: Vec<_> = decompress_all_zlib_blocks(savefile_bytes)
        .into_iter()
        .flatten()
        .collect();

    let _ = fs::write("uncompressed_save", &decompressed);

    let mut cursor = Cursor::new(decompressed.as_slice());
    cursor.seek(SeekFrom::Start(8))?;

    let options = OptionsInfo::deserialize(&mut cursor)?;

    println!("{:?}", options);

    let num_heroes = read_i32(&mut cursor)?;

    println!("have {num_heroes} heroes");
    for _ in 0..num_heroes {
        let hero = HeroInfo::deserialize(&mut cursor)?;
        println!("{:?}", hero);

        let equipments = read_i32(&mut cursor)?;
        for _ in 0..equipments {
            let equipment = EquipmentInfo::deserialize(&mut cursor);
            println!("{:?}", equipment);
        }
    }

    let pattern = "CAMPDW".as_bytes();

    let pos = decompressed
        .windows(pattern.len())
        .position(|item| item == pattern)
        .ok_or(anyhow!("failed to seek to progress info"))?;

    cursor.seek(SeekFrom::Start(pos as u64 - 4))?;

    let mut before = cursor.position();
    loop {
        let tag = read_string(&mut cursor);

        if let Ok(tag) = tag {
            if let Some(tag) = tag {
                if !tag
                    .chars()
                    .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase())
                {
                    break;
                }
            } else {
                break;
            }
        } else {
            break;
        }
        let _mask = read_i32(&mut cursor)?;
        before = cursor.position();
    }
    cursor.set_position(before);

    // now we get size of next array
    let size = read_i32(&mut cursor)?;

    for _ in 0..size {
        read_string(&mut cursor)?;
        read_i32(&mut cursor)?;
    }

    cursor.seek_relative(4 + 3 * 4)?;

    let size = read_i32(&mut cursor)?;

    println!("have {size} box equipments");

    for _ in 0..size {
        let equipment = EquipmentInfo::deserialize(&mut cursor);
        println!("{:?}", equipment?);
    }

    let size = read_i32(&mut cursor)?;
    println!("have {size} hero equipments"); // what is this? 

    for _ in 0..size {
        let equipment = EquipmentInfo::deserialize(&mut cursor);
        println!("{:?}", equipment?);
    }

    let size = read_i32(&mut cursor)?;
    println!("have {size} lobby equipments");

    for _ in 0..size {
        let equipment = EquipmentInfo::deserialize(&mut cursor);
        println!("{:?}", equipment?);
    }

    Ok(())
}
