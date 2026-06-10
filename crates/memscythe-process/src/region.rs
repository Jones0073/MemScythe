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

impl RegionPermissions {
    pub fn is_readable(&self) -> bool {
        self.readable
    }
}

#[cfg(target_os = "windows")]
impl RegionPermissions {
    pub fn from_windows_memory_basic_information(
        mbi: &windows::Win32::System::Memory::MEMORY_BASIC_INFORMATION,
    ) -> Self {
        Self::from_windows_state_protect_and_type(mbi.State.0, mbi.Protect.0, mbi.Type.0)
    }

    pub fn from_windows_protect_and_type(protect: u32, memory_type: u32) -> Self {
        use windows::Win32::System::Memory::MEM_COMMIT;

        Self::from_windows_state_protect_and_type(MEM_COMMIT.0, protect, memory_type)
    }

    pub fn from_windows_state_protect_and_type(state: u32, protect: u32, memory_type: u32) -> Self {
        use windows::Win32::System::Memory::{
            MEM_COMMIT, MEM_PRIVATE, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
            PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, PAGE_NOCACHE, PAGE_READONLY,
            PAGE_READWRITE, PAGE_WRITECOMBINE, PAGE_WRITECOPY,
        };

        let private = memory_type == MEM_PRIVATE.0;

        if state != MEM_COMMIT.0 || protect & PAGE_GUARD.0 != 0 {
            return Self {
                readable: false,
                writable: false,
                executable: false,
                private,
            };
        }

        let basic_protect = protect & !(PAGE_GUARD.0 | PAGE_NOCACHE.0 | PAGE_WRITECOMBINE.0);

        match basic_protect {
            value if value == PAGE_NOACCESS.0 => Self {
                readable: false,
                writable: false,
                executable: false,
                private,
            },

            value if value == PAGE_READONLY.0 => Self {
                readable: true,
                writable: false,
                executable: false,
                private,
            },

            value if value == PAGE_READWRITE.0 => Self {
                readable: true,
                writable: true,
                executable: false,
                private,
            },

            value if value == PAGE_WRITECOPY.0 => Self {
                readable: true,
                writable: true,
                executable: false,
                private,
            },

            value if value == PAGE_EXECUTE.0 => Self {
                readable: false,
                writable: false,
                executable: true,
                private,
            },

            value if value == PAGE_EXECUTE_READ.0 => Self {
                readable: true,
                writable: false,
                executable: true,
                private,
            },

            value if value == PAGE_EXECUTE_READWRITE.0 => Self {
                readable: true,
                writable: true,
                executable: true,
                private,
            },

            value if value == PAGE_EXECUTE_WRITECOPY.0 => Self {
                readable: true,
                writable: true,
                executable: true,
                private,
            },

            _ => Self {
                readable: false,
                writable: false,
                executable: false,
                private,
            },
        }
    }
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
