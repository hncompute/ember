use std::{
    collections::BTreeMap,
    ffi::CString,
    fs::File,
    os::unix::ffi::OsStrExt,
    path::Path,
    sync::{Arc, Mutex},
};

use base::{
    Error, MappedRegion, MemoryMapping, Result, SafeDescriptor, descriptor::FromRawDescriptor,
    errno_result, error, ioctl,
};
use libc::{ENOSYS, O_CLOEXEC, O_RDWR, open64};
use memory::GuestMemory;

use crate::{
    KVM_GET_API_VERSION, MemIdx,
    bindings::{KVM_API_VERSION, KVM_GET_VCPU_MMAP_SIZE},
};

pub struct Kvm {
    kvm: SafeDescriptor,
    vcpu_mmap_size: usize,
}

impl Kvm {
    pub fn new_with_path(device_path: &Path) -> Result<Kvm> {
        let c_path = CString::new(device_path.as_os_str().as_bytes()).unwrap();
        // Safe: We give a null-terminated(\0) string
        let ret = unsafe { open64(c_path.as_ptr(), O_RDWR | O_CLOEXEC) };
        if ret < 0 {
            return errno_result();
        }

        // Safe because we verify that ret is valid and we own the fd here
        let kvm = unsafe { SafeDescriptor::from_raw_descriptor(ret) };

        // Safe because we know the descriptor is valid
        let version = unsafe { ioctl(&kvm, KVM_GET_API_VERSION) };
        if version < 0 {
            return errno_result();
        }

        // Per the kernel KVM API documentation: "Applications should refuse to run if
        // KVM_GET_API_VERSION returns a value other than 12."
        if version as u32 != KVM_API_VERSION {
            error!(
                "KVM_GET_API_VERSION: expected {}, got {}",
                KVM_API_VERSION, version,
            );
            return Err(Error::new(ENOSYS));
        }

        // Safe because we know that our file is a KVM fd.
        let res = unsafe { ioctl(&kvm, KVM_GET_VCPU_MMAP_SIZE as _) };
        if res <= 0 {
            return errno_result();
        }
        let vcpu_mmap_size = res as usize;

        Ok(Kvm {
            kvm,
            vcpu_mmap_size,
        })
    }
}

pub struct KvmVm {
    kvm: Kvm,
    vm: SafeDescriptor,
    guest_mem: GuestMemory,
    mem_regions: Mutex<BTreeMap<MemIdx, Box<dyn MappedRegion>>>,
}

pub struct KvmVcpu {
    #[cfg(target_arch = "x86_64")]
    kvm: Kvm,
    vm: SafeDescriptor,
    vcpu: File,
    id: usize,
    run_mmap: Arc<MemoryMapping>,
}
