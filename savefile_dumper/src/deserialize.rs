use anyhow::Result;
use anyhow::anyhow;
use std::io::Read;

const MAX_PREALLOCATED_ITEMS: usize = 1024;

pub trait SaveFileDeserialize: Sized {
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

impl<T, const N: usize> SaveFileDeserialize for [T; N]
where
    T: SaveFileDeserialize,
{
    fn deserialize<R: Read>(r: &mut R) -> Result<[T; N]> {
        let items = (0..N)
            .map(|_| T::deserialize(r))
            .collect::<Result<Vec<T>>>()?;
        Ok(items
            .try_into()
            .unwrap_or_else(|_| unreachable!("collected exactly N items")))
    }
}

impl<T> SaveFileDeserialize for Vec<T>
where
    T: SaveFileDeserialize,
{
    fn deserialize<R: Read>(r: &mut R) -> Result<Vec<T>> {
        let size = usize::try_from(i32::deserialize(r)?)?;
        // The count is untrusted; let the vector grow instead of trusting it for capacity.
        let mut res = Vec::with_capacity(size.min(MAX_PREALLOCATED_ITEMS));
        for _ in 0..size {
            res.push(T::deserialize(r)?);
        }
        Ok(res)
    }
}
