use crate::error::ParseRegionPermissionsError;

use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Address(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionPermissions {
    pub readable: bool,
    pub writable: bool,
    pub executable: bool,
    pub private: bool,
}

impl FromStr for RegionPermissions {
    type Err = ParseRegionPermissionsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();

        let readable = match chars.next() {
            Some('r') => true,
            Some('-') => false,
            Some(ch) => return Err(ParseRegionPermissionsError::InvalidReadable(ch)),
            None => return Err(ParseRegionPermissionsError::InvalidLength { actual: 0 }),
        };

        let writable = match chars.next() {
            Some('w') => true,
            Some('-') => false,
            Some(ch) => return Err(ParseRegionPermissionsError::InvalidWritable(ch)),
            None => return Err(ParseRegionPermissionsError::InvalidLength { actual: 1 }),
        };

        let executable = match chars.next() {
            Some('x') => true,
            Some('-') => false,
            Some(ch) => return Err(ParseRegionPermissionsError::InvalidExecutable(ch)),
            None => return Err(ParseRegionPermissionsError::InvalidLength { actual: 2 }),
        };

        let private = match chars.next() {
            Some('p') => true,
            Some('s') => false,
            Some(ch) => return Err(ParseRegionPermissionsError::InvalidSharing(ch)),
            None => return Err(ParseRegionPermissionsError::InvalidLength { actual: 3 }),
        };

        if chars.next().is_some() {
            return Err(ParseRegionPermissionsError::InvalidLength {
                actual: s.chars().count(),
            });
        }

        Ok(Self {
            readable,
            writable,
            executable,
            private,
        })
    }
}

impl RegionPermissions {
    pub fn is_readable(&self) -> bool {
        self.readable
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryMapRegion {
    pub start: Address,
    pub end: Address,
    pub permissions: RegionPermissions,
    pub pathname: Option<String>,
}

impl MemoryMapRegion {
    pub fn len(&self) -> usize {
        self.end.0 - self.start.0
    }

    pub fn is_empty(&self) -> bool {
        self.start.0 >= self.end.0
    }

    pub fn is_readable(&self) -> bool {
        self.permissions.is_readable()
    }
}
