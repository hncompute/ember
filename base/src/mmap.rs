use std::io;

use remain::sorted;
use serde::{Deserialize, Serialize};

use crate::descriptor::AsRawDescriptor;

#[sorted]
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("requested memory out of range")]
    InvalidAddress,
    #[error("requested alignment is incompatible")]
    InvalidAlignment,
    #[error("invalid argument provided when creating mapping")]
    InvalidArgument,
    #[error("requested offset is out of range of off_t")]
    InvalidOffset,
    #[error(
        "requested memory range spans past the end of the region: offset={0} count={1} region_size={2}"
    )]
    InvalidRange(usize, usize, usize),
    #[error("requested memory is not page aligned")]
    NotPageAligned,
    #[error("failed to read from file to memory: {0}")]
    ReadToMemory(#[source] io::Error),
    #[error("`remove_mapping` is unsupported")]
    RemoveMappingIsUnsupported,
    #[error("system call failed while creating the mapping: {0}")]
    StdSyscallFailed(io::Error),
    #[error("mmap related system call failed: {0}")]
    SystemCallFailed(#[source] crate::Error),
    #[error("failed to write from memory to file: {0}")]
    WriteFromMemory(#[source] io::Error),
}
pub type Result<T> = std::result::Result<T, Error>;

/// Wrap an anonymous shared memory mapping in the current process.
#[derive(Debug)]
pub struct MemoryMapping {
    addr: *mut u8,
    size: usize,
}

/// A range of memory that can be msynced? to abstract over different types of memory mappings
/// Safe when we can guarantee ptr .. ptr + size is a mapped region owned by this object
/// and this region cannot be ummaped during `MappedRegion` lifetime
pub unsafe trait MappedRegion: Send + Sync {
    /// Return a pointer to the beginning of the memory region.
    fn as_ptr(&self) -> *mut u8;

    /// Return the size of the memory region in bytes
    fn size(&self) -> usize;

    /// Map bytes starting at fd_offset to the region in fd starting from offset. Must be
    /// page-aligned.
    fn add_fd_mapping(
        &mut self,
        offset: usize,
        size: usize,
        fd: &dyn AsRawDescriptor,
        fd_offset: u64,
        prot: Protection,
    ) -> Result<()> {
        Err(Error::RemoveMappingIsUnsupported)
    }

    /// Remove mapping starting at offset
    fn remove_mapping(&mut self, offset: usize, size: usize) -> Result<()> {
        Err(Error::RemoveMappingIsUnsupported)
    }
}

/// Memory access type for anonymous shared memory mapping.
#[derive(Copy, Clone, Default, Eq, PartialEq, Serialize, Deserialize, Debug)]
pub struct Protection {
    pub(crate) read: bool,
    pub(crate) write: bool,
}
