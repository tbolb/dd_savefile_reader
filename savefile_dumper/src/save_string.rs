use crate::{SaveFileDeserialize, SaveFileSerialize};
use anyhow::{Context, Result, bail};
use encoding_rs::WINDOWS_1252;
use std::fmt;
use std::io::{Read, Write};

/// Longest string payload accepted from a save; real strings are short, and
/// the length prefix is untrusted.
const MAX_STRING_BYTES: usize = 1 << 20;
const UTF16_UNIT_BYTES: usize = 2;

/// On-disk string encoding, chosen per string by the sign of the length prefix
/// (UE3 `FString` serialization: negative means UTF-16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringEncoding {
    Cp1252,
    Utf16,
}

fn encoding_of_len(raw_len: i32) -> StringEncoding {
    if raw_len < 0 {
        StringEncoding::Utf16
    } else {
        StringEncoding::Cp1252
    }
}

/// A save file string that re-serializes to its original bytes (length
/// prefix, encoding, `""` vs zero-length vs `" "`) until its text is changed.
///
/// Edited text is encoded the way UE3's `FString` serializer does it: pure
/// ASCII as CP1252, anything else as UTF-16. The format picks the encoding per
/// string, so text that CP1252 cannot represent is never rejected or lossy.
#[derive(Clone)]
pub struct SaveString {
    text: String,
    original_text: String,
    /// Length prefix and payload exactly as read.
    original_bytes: Vec<u8>,
    original_encoding: StringEncoding,
}

impl SaveString {
    /// The text, or `None` when blank (`""` or `" "`), which the game uses
    /// for "not set".
    pub fn non_blank(&self) -> Option<&str> {
        let text = self.text.as_str();
        (!text.is_empty() && text != " ").then_some(text)
    }

    /// The exact decoded text; `""` for both zero-length and NUL-only strings.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Replaces the text. Rejects NUL, which would terminate the string early
    /// in the game.
    pub fn set(&mut self, text: impl Into<String>) -> Result<()> {
        let text = text.into();
        if text.contains('\0') {
            bail!("save strings cannot contain NUL characters: {text:?}");
        }
        self.text = text;
        Ok(())
    }

    fn is_unchanged(&self) -> bool {
        self.text == self.original_text
    }

    /// The encoding the string will be written with.
    pub fn encoding(&self) -> StringEncoding {
        if self.is_unchanged() {
            self.original_encoding
        } else if self.text.is_ascii() {
            StringEncoding::Cp1252
        } else {
            StringEncoding::Utf16
        }
    }
}

/// Equal when the texts are equal, regardless of on-disk representation.
impl PartialEq for SaveString {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for SaveString {}

impl fmt::Debug for SaveString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.text, f)
    }
}

impl SaveFileDeserialize for SaveString {
    fn deserialize<R: Read>(r: &mut R) -> Result<Self> {
        let raw_len = i32::deserialize(r)?;
        let encoding = encoding_of_len(raw_len);
        let unit_bytes = match encoding {
            StringEncoding::Utf16 => UTF16_UNIT_BYTES,
            StringEncoding::Cp1252 => 1,
        };
        let size = (raw_len.unsigned_abs() as usize)
            .checked_mul(unit_bytes)
            .filter(|&size| size <= MAX_STRING_BYTES)
            .with_context(|| {
                format!("string length {raw_len} exceeds the {MAX_STRING_BYTES} byte limit")
            })?;

        let mut bytes = raw_len.to_le_bytes().to_vec();
        bytes.resize(bytes.len() + size, 0);
        r.read_exact(&mut bytes[size_of::<i32>()..])?;

        // The payload ends with a NUL terminator that is not part of the text.
        let payload = &bytes[size_of::<i32>()..];
        let payload = &payload[..payload.len().saturating_sub(unit_bytes)];
        let text = match encoding {
            StringEncoding::Utf16 => {
                let units: Vec<u16> = payload
                    .as_chunks::<UTF16_UNIT_BYTES>()
                    .0
                    .iter()
                    .map(|&unit| u16::from_le_bytes(unit))
                    .collect();
                String::from_utf16_lossy(&units)
            }
            StringEncoding::Cp1252 => WINDOWS_1252
                .decode_without_bom_handling(payload)
                .0
                .into_owned(),
        };

        Ok(Self {
            original_text: text.clone(),
            text,
            original_bytes: bytes,
            original_encoding: encoding,
        })
    }
}

impl SaveFileSerialize for SaveString {
    fn serialize<W: Write>(&self, w: &mut W) -> Result<()> {
        if self.is_unchanged() {
            w.write_all(&self.original_bytes)?;
            return Ok(());
        }
        if self.text.is_empty() {
            w.write_all(&0i32.to_le_bytes())?;
            return Ok(());
        }
        match self.encoding() {
            StringEncoding::Cp1252 => {
                let len = i32::try_from(self.text.len() + 1)?;
                w.write_all(&len.to_le_bytes())?;
                w.write_all(self.text.as_bytes())?;
                w.write_all(&[0])?;
            }
            StringEncoding::Utf16 => {
                let units: Vec<u16> = self.text.encode_utf16().chain([0]).collect();
                let len = -i32::try_from(units.len())?;
                w.write_all(&len.to_le_bytes())?;
                for unit in units {
                    w.write_all(&unit.to_le_bytes())?;
                }
            }
        }
        Ok(())
    }
}
