use crate::platform::linux::{maps::parse_maps, process_vm::{ProcessVmReader, ProcessVmWriter}};
use crate::{Error, MemoryMapRegion, Pid, ProcessMemory, Result};

#[derive(Debug)]
pub struct LinuxProcess {
    pid: Pid,
    reader: ProcessVmReader,
    writer: ProcessVmWriter,
}

impl LinuxProcess {
    pub fn open(pid: Pid) -> Result<Self> {
        let reader = ProcessVmReader::open(pid)?;
        let writer = ProcessVmWriter::open(pid)?;
        Ok(Self { pid, reader, writer})
    }
}

impl ProcessMemory for LinuxProcess {
    fn pid(&self) -> Pid {
        self.pid
    }

    fn regions(&self) -> Result<Vec<MemoryMapRegion>> {
        parse_maps(self.pid)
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

        let mut address = region.start.0;
        let end = region.end.0;
        let mut buf = vec![0_u8; chunk_size];

        while address < end {
            let remaining = end - address;
            let len = remaining.min(chunk_size);

            match self.reader.read_at(address, &mut buf[..len]) {
                Ok(0) => {
                    address = address.saturating_add(4096);
                }
                Ok(n) => {
                    on_chunk(address, &buf[..n])?;
                    address = address.saturating_add(n);
                }
                Err(err @ (Error::PermissionDenied(_) | Error::ProcessNotFound(_))) => {
                    return Err(err);
                }
                Err(_) => {
                    // skip page on error
                    // TODO: may fail repetedly if read is large
                    address = address.saturating_add(4096);
                }
            }
        }

        Ok(())
    }

    fn read_exact(&self, address: usize, buf: &mut [u8]) -> Result<()> {
        self.reader.read_exact_at(address, buf)
    }

    fn write(&self, address: usize, buf: &[u8]) -> Result<()> {
        self.writer.write_all_at(address, buf)
    }
}
