use crate::{MemorySnapshotRegion, ScanValue};
use memscythe_process::Address;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanHit<T> {
    pub address: Address,
    pub value: T,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Scanner;

impl Scanner {
    pub fn new() -> Self {
        Self
    }

    pub fn scan_exact<T>(&self, region: &MemorySnapshotRegion, needle: &T) -> Vec<ScanHit<T>>
    where
        T: ScanValue,
    {
        self.scan_exact_bytes(region.start, &region.bytes, needle)
    }

    pub fn scan_exact_bytes<T>(&self, start: Address, bytes: &[u8], needle: &T) -> Vec<ScanHit<T>>
    where
        T: ScanValue,
    {
        if bytes.len() < T::SIZE {
            return Vec::new();
        }

        let mut target_bytes = vec![0u8; T::SIZE];
        needle
            .write_ne_bytes(&mut target_bytes)
            .expect("buffer has correct size");

        bytes
            .windows(T::SIZE)
            .enumerate()
            .filter_map(|(offset, window)| {
                if window == target_bytes.as_slice() {
                    Some(ScanHit {
                        address: Address(start.0 + offset),
                        value: *needle,
                    })
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn count_exact_bytes<T>(&self, bytes: &[u8], needle: &T) -> usize
    where
        T: ScanValue,
    {
        if bytes.len() < T::SIZE {
            return 0;
        }

        bytes
            .windows(T::SIZE)
            .filter(|window| T::from_ne_bytes(window).is_some_and(|value| value == *needle))
            .count()
    }

    pub fn read_value_at<T>(&self, region: &MemorySnapshotRegion, address: Address) -> Option<T>
    where
        T: ScanValue,
    {
        let offset = address.0.checked_sub(region.start.0)?;
        let end = offset.checked_add(T::SIZE)?;

        if end > region.bytes.len() {
            return None;
        }

        T::from_ne_bytes(&region.bytes[offset..end])
    }
}
