use crate::{Address, MemoryMapRegion, Pid, RegionPermissions, Result};
use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

pub fn parse_maps(pid: Pid) -> Result<Vec<MemoryMapRegion>> {
    let path = format!("/proc/{}/maps", pid.0);
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut mappings = Vec::new();

    for line in reader.lines() {
        let line = line?;

        let mut parts = line.split_whitespace();

        let Some(range) = parts.next() else {
            continue;
        };

        let Some(perms_str) = parts.next() else {
            continue;
        };

        let perms: RegionPermissions = perms_str.parse()?;

        let _offset = parts.next();
        let _dev = parts.next();
        let _inode = parts.next();

        let pathname = parts.next().map(ToOwned::to_owned);

        let Some((start_hex, end_hex)) = range.split_once('-') else {
            continue;
        };

        let start = usize::from_str_radix(start_hex, 16).map_err(|err| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("bad start address: {err}"),
            )
        })?;

        let end = usize::from_str_radix(end_hex, 16).map_err(|err| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("bad end address: {err}"),
            )
        })?;

        mappings.push(MemoryMapRegion {
            start: Address(start),
            end: Address(end),
            permissions: perms,
            pathname,
        });
    }

    Ok(mappings)
}
