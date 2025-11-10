use crate::serialization::serialize::Serialize;
use byteorder::{LittleEndian, WriteBytesExt};

pub struct CompactSize {
    // note value is private to ensure size constraints are enforced
    value: u32,
}

const MAX_PROTOC_LEN: u64 = 0xFFFF_FFFF; // they have a max value in zebra
impl From<usize> for CompactSize {
    fn from(value: usize) -> Self {
        if value > MAX_PROTOC_LEN as usize {
            panic!("CompactSize value exceeds maximum allowed length");
        }
        CompactSize {
            value: value as u32,
        }
    }
}

pub struct CompactSize64(u64);

impl Serialize for CompactSize64 {
    fn serialize<W: std::io::Write>(&self, mut writer: W) -> std::io::Result<()> {
        let n = self.0;
        match n {
            // now we can segregate the logic
            0x00..=0xfc => writer.write_u8(n as u8)?,
            _ => {
                writer.write_u8(0xff)?;
                writer.write_u64::<LittleEndian>(n)?;
            }
        }
        Ok(())
    }
}

// now just reverse desrialize logic. quite straightforward
