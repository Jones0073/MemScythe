use memscythe_process::MemoryMapRegion;

#[derive(Debug, Clone, Copy)]
pub struct ScanJob {
    pub address: usize,
    pub len: usize,
}

pub fn make_scan_jobs(regions: &[MemoryMapRegion], chunk_size: usize) -> Vec<ScanJob> {
    let mut jobs = Vec::new();

    for region in regions {
        let mut address = region.start.0;
        let end = region.end.0;

        while address < end {
            let remaining = end - address;
            let len = remaining.min(chunk_size);

            jobs.push(ScanJob { address, len });

            address = address.saturating_add(len);
        }
    }

    jobs
}