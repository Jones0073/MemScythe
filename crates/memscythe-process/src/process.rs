use crate::{MemoryMapRegion, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pid(pub u32);

pub trait ProcessMemory {
    fn pid(&self) -> Pid;

    fn regions(&self) -> Result<Vec<MemoryMapRegion>>;

    fn read_region_chunks<F>(
        &self,
        region: &MemoryMapRegion,
        chunk_size: usize,
        on_chunk: F,
    ) -> Result<()>
    where
        F: FnMut(usize, &[u8]) -> Result<()>;

    fn read_exact(&self, address: usize, buf: &mut [u8]) -> Result<()>;

    fn write(&self, address: usize, buf: &[u8]) -> Result<()>;
}
