use byteorder::WriteBytesExt;
use std::io;
use std::io::Write;

pub trait Serialize {
    fn serialize<W: Write>(&self, writer: W) -> io::Result<()>;

    fn serialize_to_vec(&self) -> io::Result<Vec<u8>> {
        let mut vec = Vec::new();
        self.serialize(&mut vec)?;
        Ok(vec)
    }
    // they also have an interesting fakewriter for testing
    // might impl if needed
}
