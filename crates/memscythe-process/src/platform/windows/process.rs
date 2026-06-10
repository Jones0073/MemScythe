use crate::{
    MemoryMapRegion, Pid, ProcessMemory, Result,
    platform::windows::process_memory::ProcessMemoryAccessor,
};

const PAGE_SIZE: usize = 4096;

#[derive(Debug)]
pub struct WindowsProcess {
    pid: Pid,
    reader: ProcessMemoryAccessor,
}

impl WindowsProcess {
    pub fn open(pid: Pid) -> Result<Self> {
        let reader = ProcessMemoryAccessor::open(pid)?;
        // let writer = ProcessVmWriter::open(pid)?;
        Ok(Self { pid, reader })
    }
}

impl ProcessMemory for WindowsProcess {
    fn pid(&self) -> Pid {
        self.pid
    }

    fn regions(&self) -> Result<Vec<MemoryMapRegion>> {
        let mut regions = Vec::new();
        let mut address = 0usize;

        while let Some(region) = self.reader.query_region(address) {
            let next_address = region.end.0;

            if next_address <= address {
                break;
            }

            regions.push(region);
            address = next_address;
        }

        Ok(regions)
    }

    fn read_region_chunks<F>(
        &self,
        region: &MemoryMapRegion,
        chunk_size: usize,
        mut on_chunk: F,
    ) -> Result<()>
    where
        F: FnMut(usize, &[u8]) -> Result<()>,
    {
        if !region.is_readable() {
            return Ok(());
        }

        if chunk_size == 0 {
            return Ok(());
        }

        if region.is_empty() {
            return Ok(());
        }

        let mut address = region.start.0;
        let end = region.end.0;

        let mut buffer = vec![0u8; chunk_size];

        while address < end {
            let remaining = end.saturating_sub(address);
            let current_chunk_size = remaining.min(chunk_size);

            let chunk = &mut buffer[..current_chunk_size];

            match self.reader.read_at(address, chunk) {
                Ok(0) => {
                    address = address.saturating_add(PAGE_SIZE);
                }
                Ok(bytes_read) => {
                    on_chunk(address, &chunk[..bytes_read])?;
                    address = address.saturating_add(bytes_read);
                }
                Err(_) => {
                    address = address.saturating_add(PAGE_SIZE);
                }
            }
        }
        Ok(())
    }

    fn read_exact(&self, address: usize, buf: &mut [u8]) -> Result<()> {
        self.reader.read_exact_at(address, buf)
    }

    fn write(&self, address: usize, buf: &[u8]) -> Result<()> {
        self.reader.write_exact_at(address, buf)
    }
}
