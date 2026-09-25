use anyhow::Result;
use anyhow::anyhow;
use std::io::{BufRead, Read};

use crate::LinearColor;

pub fn read_bool<R: Read>(r: &mut R) -> Result<bool> {
    let mut b = [0u8; 1];
    r.read_exact(&mut b)?;
    match b[0] {
        0 => Ok(false),
        1 => Ok(true),
        other => Err(anyhow!("invalid boolean value: {}", other)),
    }
}

pub fn read_i8<R: Read>(r: &mut R) -> Result<i8> {
    let mut b = [0u8; 1];
    r.read_exact(&mut b)?;
    Ok(b[0] as i8)
}

pub fn read_i32<R: Read>(r: &mut R) -> Result<i32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(i32::from_le_bytes(b))
}

pub fn read_f32<R: Read>(r: &mut R) -> Result<f32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(f32::from_le_bytes(b))
}

pub fn read_i8_array<R: Read, const N: usize>(r: &mut R) -> Result<[i8; N]> {
    let mut arr = [0i8; N];
    for item in arr.iter_mut().take(N) {
        let mut byte = [0u8; 1];
        r.read_exact(&mut byte)?;
        *item = byte[0] as i8;
    }
    Ok(arr)
}

pub fn read_i32_array<R: Read, const N: usize>(r: &mut R) -> Result<[i32; N]> {
    let mut arr = [0i32; N];
    for item in arr.iter_mut().take(N) {
        let mut byte = [0u8; 4];
        r.read_exact(&mut byte)?;
        *item = i32::from_le_bytes(byte);
    }
    Ok(arr)
}

pub fn read_i8_vec<R: Read>(r: &mut R) -> Result<Vec<i8>> {
    let size = usize::try_from(read_i32(r)?)?;
    let mut res = Vec::with_capacity(size);
    for _ in 0..size {
        let mut byte = [0u8; 1];
        r.read_exact(&mut byte)?;
        res.push(byte[0] as i8);
    }
    Ok(res)
}

pub fn read_i32_vec<R: Read>(r: &mut R) -> Result<Vec<i32>> {
    let size = usize::try_from(read_i32(r)?)?;
    let mut res = Vec::with_capacity(size);
    for _ in 0..size {
        let mut byte = [0u8; 4];
        r.read_exact(&mut byte)?;
        res.push(i32::from_le_bytes(byte));
    }
    Ok(res)
}

pub fn read_linear_color<R: Read>(cursor: &mut R) -> Result<LinearColor> {
    let r = read_f32(cursor)?;
    let g = read_f32(cursor)?;
    let b = read_f32(cursor)?;
    let a = read_f32(cursor)?;
    Ok(LinearColor { r, g, b, a })
}

pub fn read_string<R: Read + BufRead>(r: &mut R) -> Result<Option<String>> {
    let size = read_i32(r)?;

    // two character encodings! utf16 for negative sizes and utf8 otherwise.
    let utf16 = size < 0;

    let mut size = u32::try_from(size.abs())? as usize;

    if utf16 {
        size *= 2;
    }

    if size == 0 {
        return Ok(None);
    }

    let mut buffer = vec![0u8; size];
    r.read_exact(&mut buffer)?;

    let s = if utf16 {
        let buffer: Vec<u16> = buffer
            .chunks_exact(2)
            .into_iter()
            .map(|a| u16::from_le_bytes([a[0], a[1]]))
            .collect();

        String::from_utf16_lossy(&buffer[..buffer.len() - 1])
    } else {
        String::from_utf8_lossy(&buffer[..buffer.len() - 1]).to_string()
    };

    Ok(if s.is_empty() || s == " " {
        None
    } else {
        Some(s.to_string())
    })
}
