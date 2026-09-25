use crate::container::{self, DunContainer};
use crate::deserialize::SaveFileDeserialize;
use crate::save_info::{EquipmentInfo, ItemLocation, SaveFileInfo};
use crate::serialize::SaveFileSerialize;
use anyhow::{Context, Result};
use std::io::Cursor;

/// Bytes before the part of the payload that `data_size` counts.
const DATA_SIZE_PREFIX: usize = 8;
const DATA_SIZE_OFFSET: usize = 4;

/// A decoded `.dun` save that can be browsed, modified and written back out.
#[derive(Debug, Clone)]
pub struct SaveFile {
    container: DunContainer,
    info: SaveFileInfo,
    /// Payload bytes after the parsed info, preserved verbatim.
    unparsed_data: Vec<u8>,
    /// Bytes after the compressed data (usually empty).
    trailing: Vec<u8>,
}

impl SaveFile {
    /// Decompresses and parses a `.dun` file, verifying the container CRC.
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        let (container, payload, trailing) = container::decompress(data)?;

        let mut cursor = Cursor::new(&payload);
        let info = SaveFileInfo::deserialize(&mut cursor).context("failed to parse save data")?;
        let consumed = cursor.position() as usize;
        let unparsed_data = payload[consumed..].to_vec();

        Ok(Self {
            container,
            info,
            unparsed_data,
            trailing,
        })
    }

    /// Serializes back into a valid `.dun` file, recomputing `data_size` and
    /// the container CRC. An unmodified save reproduces the original payload.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut payload = Vec::new();
        self.info.serialize(&mut payload)?;

        let data_size = i32::try_from(payload.len() - DATA_SIZE_PREFIX)?;
        payload[DATA_SIZE_OFFSET..DATA_SIZE_PREFIX].copy_from_slice(&data_size.to_le_bytes());

        payload.extend_from_slice(&self.unparsed_data);

        container::compress(&self.container, &payload, &self.trailing)
    }

    pub fn info(&self) -> &SaveFileInfo {
        &self.info
    }

    pub fn info_mut(&mut self) -> &mut SaveFileInfo {
        &mut self.info
    }

    pub fn equipment(&self, location: ItemLocation) -> Option<&EquipmentInfo> {
        self.info.equipment(location)
    }

    pub fn equipment_mut(&mut self, location: ItemLocation) -> Option<&mut EquipmentInfo> {
        self.info.equipment_mut(location)
    }

    /// Payload bytes that follow the known fields.
    pub fn unparsed_data(&self) -> &[u8] {
        &self.unparsed_data
    }
}
