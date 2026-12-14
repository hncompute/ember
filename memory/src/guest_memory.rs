use std::sync::Arc;

use remain::sorted;

use crate::GuestAddress;
use base::MemoryMapping;

#[sorted]
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum MemoryRegionPurpose {
    #[default]
    GuestMemoryRegion,
    /// Area that should be backed by GuestMemory but reported as reserved to the guest
    ReservedMemory,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct MemoryRegionOptions {
    pub purpose: MemoryRegionPurpose,
    pub align: u64,
}

impl MemoryRegionOptions {
    pub fn new() -> MemoryRegionOptions {
        Default::default()
    }

    pub fn purpose(mut self, purpose: MemoryRegionPurpose) -> Self {
        self.purpose = purpose;
        self
    }

    pub fn align(mut self, alignment: u64) -> Self {
        self.align = alignment;
        self
    }
}

/// Track memory regions and where they are mapped in the guest,
/// along with shm (shared memory file for processes to communicate by sharing)
/// descriptors of the underlying memory regions
#[derive(Clone, Debug)]
pub struct GuestMemory {
    /// A region of memory mapped memory?
    regions: Arc<[MemoryRegion]>,
}

/// holding the memory mapping with its offset in guest memory
#[derive(Debug)]
pub struct MemoryRegion {
    mapping: MemoryMapping,
    guest_base: GuestAddress,
}
