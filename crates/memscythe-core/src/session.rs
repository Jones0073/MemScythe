use crate::{ScanHit, ScanValue, Scanner, scan_job::make_scan_jobs};
use memscythe_process::{Address, MemoryMapRegion, ProcessMemory, Result};
use rayon::prelude::*;


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanPredicate<T> {
    Exact(T),
    Changed,
    Unchanged,
    Increased,
    Decreased,
    GreaterThan(T),
    LessThan(T),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanStage {
    Empty,
    Initial,
    Rescanned,
}

#[derive(Debug, Clone)]
pub struct ScanSession<T>
where
    T: ScanValue,
{
    regions: Vec<MemoryMapRegion>,
    hits: Vec<ScanHit<T>>,
    stage: ScanStage,
    scan_count: usize,
    chunk_size: usize,
}

impl<T> Default for ScanSession<T>
where
    T: ScanValue,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ScanSession<T>
where
    T: ScanValue,
{
    pub fn new() -> Self {
        Self {
            regions: Vec::new(),
            hits: Vec::new(),
            stage: ScanStage::Empty,
            scan_count: 0,
            chunk_size: 1024 * 1024,
        }
    }

    pub fn clear(&mut self) {
        self.regions.clear();
        self.hits.clear();
        self.stage = ScanStage::Empty;
        self.scan_count = 0;
    }

    pub fn refresh_regions<P>(&mut self, process: &P) -> Result<()>
    where
        P: ProcessMemory,
    {
        self.regions = process
            .regions()?
            .into_iter()
            .filter(|region| region.is_readable() && !region.is_empty())
            .collect();

        self.regions.sort_by_key(|region| region.start.0);

        Ok(())
    }

    pub fn initial_scan_exact<P>(&mut self, process: &P, needle: T) -> Result<&[ScanHit<T>]>
    where
        P: ProcessMemory + Sync,
        T: ScanValue + Send + Sync,
    {
        self.refresh_regions(process)?;
        self.hits.clear();

        let jobs = make_scan_jobs(&self.regions, self.chunk_size);

        let hits_per_job: Vec<Vec<ScanHit<T>>> = jobs
            .par_iter()
            .filter_map(|job| {
                let scanner = Scanner::new();
                let mut buf = vec![0_u8; job.len];

                match process.read_exact(job.address, &mut buf) {
                    Ok(()) => {
                        let hits = scanner.scan_exact_bytes(Address(job.address), &buf, &needle);
                        Some(hits)
                    }
                    Err(_) => None,
                }   
            })
            .collect();

        self.hits = hits_per_job.into_iter().flatten().collect();

        self.stage = ScanStage::Initial;
        self.scan_count = 1;

        Ok(&self.hits)
    }

    pub fn rescan<P>(&mut self, process: &P, predicate: ScanPredicate<T>) -> Result<&[ScanHit<T>]>
    where
        P: ProcessMemory + Sync,
        T: ScanValue + Send + Sync,
    {
        if matches!(self.stage, ScanStage::Empty) {
            return Ok(&self.hits);
        }

        let retained: Vec<ScanHit<T>> = self.hits
            .par_iter()
            .filter_map(|old_hit| {
                if !self.address_is_still_mapped(old_hit.address) {
                    return None;
                }

                let current_value = read_typed_value::<P, T>(process, old_hit.address)
                    .ok()
                    .flatten()?;

                if predicate_matches(predicate, old_hit.value, current_value) {
                    Some(ScanHit {
                        address: old_hit.address,
                        value: current_value,
                    })
                } else {
                    None
                }
            })
            .collect();

        self.hits = retained;
        self.stage = ScanStage::Rescanned;
        self.scan_count += 1;

        Ok(&self.hits)
    }

    pub fn write_value<P>(&self, process: &P, address: Address, value: T) -> Result<()>
    where
        P: ProcessMemory,
    {
        process.write(address.0, &value.to_ne_bytes())
    }

    fn address_is_still_mapped(&self, address: Address) -> bool {
        let Some(end) = address.0.checked_add(T::SIZE) else {
            return false;
        };

        let idx = self.regions.partition_point(|region| region.start.0 <= address.0);

        if idx == 0 {
            return false;
        }

        let region = &self.regions[idx - 1];

        address.0 >= region.start.0 && end <= region.end.0
    }
}

fn read_typed_value<P, T>(process: &P, address: Address) -> Result<Option<T>>
where
    P: ProcessMemory,
    T: ScanValue,
{
    let mut buf = vec![0_u8; T::SIZE];

    match process.read_exact(address.0, &mut buf) {
        Ok(()) => Ok(T::from_ne_bytes(&buf)),
        Err(_) => Ok(None),
    }
}

fn predicate_matches<T>(predicate: ScanPredicate<T>, old_value: T, current_value: T) -> bool
where
    T: ScanValue,
{
    match predicate {
        ScanPredicate::Exact(expected) => current_value == expected,
        ScanPredicate::Changed => current_value != old_value,
        ScanPredicate::Unchanged => current_value == old_value,
        ScanPredicate::Increased => current_value > old_value,
        ScanPredicate::Decreased => current_value < old_value,
        ScanPredicate::GreaterThan(value) => current_value > value,
        ScanPredicate::LessThan(value) => current_value < value,
    }
}
