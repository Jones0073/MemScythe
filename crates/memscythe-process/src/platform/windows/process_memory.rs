use std::ffi::c_void;

use windows::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::{
        Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory},
        Memory::{MEMORY_BASIC_INFORMATION, VirtualQueryEx},
        Threading::{
            OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ,
            PROCESS_VM_WRITE,
        },
    },
};

use crate::{Address, Error, MemoryMapRegion, Pid, RegionPermissions, Result};

#[derive(Debug, Clone)]
pub struct ProcessMemoryAccessor {
    pid: Pid,
    handle: HANDLE,
}

impl ProcessMemoryAccessor {
    pub fn open(pid: Pid) -> Result<Self> {
        let access =
            PROCESS_QUERY_INFORMATION | PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_VM_OPERATION;

        let handle = unsafe { OpenProcess(access, false, pid.0)? };

        Ok(Self { pid, handle })
    }

    pub fn read_exact_at(&self, address: usize, buf: &mut [u8]) -> Result<()> {
        if buf.is_empty() {
            return Ok(());
        }

        let bytes_read = self.read_at(address, buf)?;

        if bytes_read != buf.len() {
            return Err(Error::PartialRead {
                pid: self.pid,
                address,
                read: bytes_read,
                requested: buf.len(),
            });
        }

        Ok(())
    }

    pub fn read_at(&self, address: usize, buf: &mut [u8]) -> Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }

        let mut bytes_read = 0;

        let result = unsafe {
            ReadProcessMemory(
                self.handle,
                address as *const c_void,
                buf.as_mut_ptr() as *mut c_void,
                buf.len(),
                Some(&mut bytes_read),
            )
        };

        match result {
            Ok(()) => Ok(bytes_read),
            Err(_) if bytes_read > 0 => Ok(bytes_read),
            Err(err) => Err(err.into()),
        }
    }

    pub fn write_exact_at(&self, address: usize, buf: &[u8]) -> Result<()> {
        if buf.is_empty() {
            return Ok(());
        }

        let mut bytes_written = 0;

        unsafe {
            WriteProcessMemory(
                self.handle,
                address as *const c_void,
                buf.as_ptr() as *const c_void,
                buf.len(),
                Some(&mut bytes_written),
            )?;
        }

        if bytes_written != buf.len() {
            return Err(Error::PartialWrite {
                pid: self.pid,
                address,
                written: bytes_written,
                requested: buf.len(),
            });
        }

        Ok(())
    }

    pub fn query_region(&self, address: usize) -> Option<MemoryMapRegion> {
        let mut mbi = MEMORY_BASIC_INFORMATION::default();

        let result = unsafe {
            VirtualQueryEx(
                self.handle,
                Some(address as *const c_void),
                &mut mbi,
                size_of::<MEMORY_BASIC_INFORMATION>(),
            )
        };

        if result == 0 {
            return None;
        }

        let start = mbi.BaseAddress as usize;
        let end = start.saturating_add(mbi.RegionSize);

        let permissions = RegionPermissions::from_windows_memory_basic_information(&mbi);

        Some(MemoryMapRegion {
            start: Address(start),
            end: Address(end),
            permissions,
            pathname: None,
        })
    }
}

impl Drop for ProcessMemoryAccessor {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}
