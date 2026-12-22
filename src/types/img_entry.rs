#[derive(Clone, Default, Debug)]
pub struct ImgEntry {
    pub offset: u32,
    pub size: u32,
    pub name: String,
}

impl ImgEntry {
    pub fn to_bytes(&self) -> [u8; 32] {
        let mut bytes = [0u8; 32];

        bytes[0..4].copy_from_slice(&self.offset.to_le_bytes());
        bytes[4..8].copy_from_slice(&self.size.to_le_bytes());

        let name_bytes = self.name.as_bytes();
        let len = name_bytes.len().min(24);

        bytes[8..8 + len].copy_from_slice(&name_bytes[..len]);

        bytes
    }
}
