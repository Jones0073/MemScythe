use memscythe_process::Address;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemorySnapshotRegion {
    pub start: Address,
    pub bytes: Vec<u8>,
}

impl MemorySnapshotRegion {
    pub fn new(start: usize, bytes: Vec<u8>) -> Self {
        Self {
            start: Address(start),
            bytes,
        }
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}
