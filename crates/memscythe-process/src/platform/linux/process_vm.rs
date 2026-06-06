use libc::{c_void, iovec, pid_t};
use std::io;

use crate::{Error, Pid, Result};

#[derive(Debug, Clone, Copy)]
pub struct ProcessVmReader {
    pid: Pid,
}

impl ProcessVmReader {
    pub fn open(pid: Pid) -> Result<Self> {
        Ok(Self { pid })
    }

    pub fn read_at(&self, address: usize, buf: &mut [u8]) -> Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }

        let local_iov = iovec {
            iov_base: buf.as_mut_ptr() as *mut c_void,
            iov_len: buf.len(),
        };

        let remote_iov = iovec {
            iov_base: address as *mut c_void,
            iov_len: buf.len(),
        };

        let nread = unsafe {
            libc::process_vm_readv(
                self.pid.0 as pid_t,
                &local_iov as *const iovec,
                1,
                &remote_iov as *const iovec,
                1,
                0,
            )
        };

        if nread == -1 {
            return Err(map_process_vm_error(self.pid));
        }

        Ok(nread as usize)
    }

    pub fn read_exact_at(&self, address: usize, buf: &mut [u8]) -> Result<()> {
        let mut total_read = 0;

        while total_read < buf.len() {
            let current_addr = address
                .checked_add(total_read)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "address overflow"))?;

            let n = self.read_at(current_addr, &mut buf[total_read..])?;

            if n == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "short read from process memory",
                )
                .into());
            }

            total_read += n;
        }

        Ok(())
    }
}


#[derive(Debug, Clone, Copy)]
pub struct ProcessVmWriter {
    pid: Pid,
}

impl ProcessVmWriter {
    pub fn open(pid: Pid) -> Result<Self> {
        Ok(Self { pid })
    }

    pub fn write_at(&self, address: usize, buf: &[u8]) -> Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }

        let local_iov = iovec {
            iov_base: buf.as_ptr() as *mut c_void,
            iov_len: buf.len(),
        };

        let remote_iov = iovec {
            iov_base: address as *mut c_void,
            iov_len: buf.len(),
        };

        let nwritten = unsafe {
            libc::process_vm_writev(
                self.pid.0 as pid_t,
                &local_iov as *const iovec,
                1,
                &remote_iov as *const iovec,
                1,
                0,
            )
        };

        if nwritten == -1 {
            return Err(map_process_vm_error(self.pid));
        }

        Ok(nwritten as usize)
    }

    pub fn write_all_at(&self, address: usize, buf: &[u8]) -> Result<()> {
        let mut total_written = 0;

        while total_written < buf.len() {
            let current_addr = address
                .checked_add(total_written)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "address overflow"))?;

            let n = self.write_at(current_addr, &buf[total_written..])?;

            if n == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "short write to process memory",
                )
                .into());
            }

            total_written += n;
        }

        Ok(())
    }
}

fn map_process_vm_error(pid: Pid) -> Error {
    let err = io::Error::last_os_error();

    match err.raw_os_error() {
        Some(libc::EPERM | libc::EACCES) => Error::PermissionDenied(pid),
        Some(libc::ESRCH) => Error::ProcessNotFound(pid),
        _ => err.into(),
    }
}