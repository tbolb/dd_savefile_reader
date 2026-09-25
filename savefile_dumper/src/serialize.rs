use anyhow::Result;
use std::io::Write;

/// Mirror of [`crate::SaveFileDeserialize`], writing exactly the bytes the
/// deserializer would read so round-trips are byte-exact.
pub trait SaveFileSerialize {
    fn serialize<W: Write>(&self, w: &mut W) -> Result<()>;
}

impl SaveFileSerialize for bool {
    fn serialize<W: Write>(&self, w: &mut W) -> Result<()> {
        w.write_all(&[u8::from(*self)])?;
        Ok(())
    }
}

impl SaveFileSerialize for i8 {
    fn serialize<W: Write>(&self, w: &mut W) -> Result<()> {
        w.write_all(&[*self as u8])?;
        Ok(())
    }
}

macro_rules! impl_serialize_le {
    ($($ty:ty),*) => {$(
        impl SaveFileSerialize for $ty {
            fn serialize<W: Write>(&self, w: &mut W) -> Result<()> {
                w.write_all(&self.to_le_bytes())?;
                Ok(())
            }
        }
    )*};
}

impl_serialize_le!(i32, f32);

impl<T, const N: usize> SaveFileSerialize for [T; N]
where
    T: SaveFileSerialize,
{
    fn serialize<W: Write>(&self, w: &mut W) -> Result<()> {
        for item in self {
            item.serialize(w)?;
        }
        Ok(())
    }
}

impl<T> SaveFileSerialize for Vec<T>
where
    T: SaveFileSerialize,
{
    fn serialize<W: Write>(&self, w: &mut W) -> Result<()> {
        let len = i32::try_from(self.len())?;
        w.write_all(&len.to_le_bytes())?;
        for item in self {
            item.serialize(w)?;
        }
        Ok(())
    }
}
