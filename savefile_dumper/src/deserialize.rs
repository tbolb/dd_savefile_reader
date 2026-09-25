use anyhow::Result;
use anyhow::anyhow;
use encoding_rs::WINDOWS_1252;
use std::io::Read;
use std::mem::MaybeUninit;

pub trait SaveFileDeserialize: Sized {
    /// Deserializes the next value `self` from the save file.
    fn deserialize<R: Read>(r: &mut R) -> Result<Self>;
}

impl SaveFileDeserialize for bool {
    fn deserialize<R: Read>(r: &mut R) -> Result<Self> {
        let mut b = [0u8; 1];
        r.read_exact(&mut b)?;
        match b[0] {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(anyhow!("invalid boolean value: {}", other)),
        }
    }
}

impl SaveFileDeserialize for i8 {
    fn deserialize<R: Read>(r: &mut R) -> Result<Self> {
        let mut b = [0u8; 1];
        r.read_exact(&mut b)?;
        Ok(b[0] as i8)
    }
}

impl SaveFileDeserialize for i32 {
    fn deserialize<R: Read>(r: &mut R) -> Result<Self> {
        let mut b = [0u8; 4];
        r.read_exact(&mut b)?;
        Ok(i32::from_le_bytes(b))
    }
}

impl SaveFileDeserialize for f32 {
    fn deserialize<R: Read>(r: &mut R) -> Result<Self> {
        let mut b = [0u8; 4];
        r.read_exact(&mut b)?;
        Ok(f32::from_le_bytes(b))
    }
}

impl SaveFileDeserialize for Option<String> {
    fn deserialize<R: Read>(r: &mut R) -> Result<Self> {
        let size = i32::deserialize(r)?;

        // two character encodings! utf16 for negative sizes and stupid windows format otherwise.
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
                .map(|a| u16::from_le_bytes([a[0], a[1]]))
                .collect();

            String::from_utf16_lossy(&buffer[..buffer.len() - 1])
        } else {
            // CP1252 / ANSI
            let (cow, _, _) = WINDOWS_1252.decode(&buffer[..buffer.len() - 1]);
            cow.into_owned()
        };

        Ok(if s.is_empty() || s == " " {
            None
        } else {
            Some(s.to_string())
        })
    }
}

impl<T, const N: usize> SaveFileDeserialize for [T; N]
where
    T: SaveFileDeserialize,
{
    fn deserialize<R: Read>(r: &mut R) -> Result<[T; N]> {
        let mut arr: [MaybeUninit<T>; N] = unsafe { MaybeUninit::uninit().assume_init() };

        for i in 0..arr.len() {
            let (prev, next) = arr.split_at_mut(i);
            let deserialized = T::deserialize(r).inspect_err(|_|
                // SAFETY: These are always already initialized by previous loop iterations
                prev.iter_mut()
                    .for_each(|e| unsafe { e.assume_init_drop() }))?;
            next[0].write(deserialized);
        }

        // SAFETY: All loop iterations must have passed meaning all deserialize was Ok meaning
        // everything is initialized
        Ok(unsafe { std::mem::transmute_copy::<[MaybeUninit<T>; N], [T; N]>(&arr) })
    }
}

impl<T> SaveFileDeserialize for Vec<T>
where
    T: SaveFileDeserialize,
{
    fn deserialize<R: Read>(r: &mut R) -> Result<Vec<T>> {
        let size = usize::try_from(i32::deserialize(r)?)?;
        let mut res = Vec::with_capacity(size);
        for _ in 0..size {
            res.push(T::deserialize(r)?);
        }
        Ok(res)
    }
}
