use base::Result;
use base::SafeDescriptor;
use base::ioctl_io_nr;
use serde::Deserialize;
use serde::Serialize;
use serde_keyvalue::FromKeyValues;
use std::arch::x86_64::CpuidResult;
use std::path::PathBuf;

pub mod kvm;
pub use self::kvm::{Kvm, KvmVcpu, KvmVm};
mod bindings;

/// An index in the list of guest-mapped memory regions.
pub type MemIdx = u32;

#[cfg(target_arch = "x86_64")]
pub mod x8664;

use crate::bindings::KVMIO;
#[cfg(target_arch = "x86_64")]
pub use crate::x8664::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, FromKeyValues)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub enum HypervisorKind {
    Kvm { device: Option<PathBuf> },
}

/// Thread-safe wrapper for VM to get/set its state
/// NOTE: Send and Sync are unsafe. Vm type is entirely of type Send and Sync.
pub trait Vm: Send + Sync {
    /// Make a shadow clone of the fd of this VM
    fn try_clone_descriptor(&self) -> Result<SafeDescriptor>;
}

/// A virtual CPU holds a virtualized thread's state like registers and interrupt state.
pub trait Vcpu: std::any::Any + Send + Sync {
    /// Run the vCPU until it exits then return the reason for the exit.
    fn run(&self) -> Result<VcpuExit>;
}

/// Reasons for vCPU exit
#[derive(Debug, Clone, Copy)]
pub enum VcpuExit {
    Exception,
    Debug,
    Hlt,
    InternalError,
    Canceled,
}

/// Trait for checking hypervisor capabilities.
pub trait Hypervisor: Send {
    /// Makes a shallow clone (copy top properties and memory references only) of this `Hypervisor`.
    fn try_clone(&self) -> Result<Self>
    where
        Self: Sized;
}

/// Contain supported feature information of the given processor.
/// This entry can be modified by the hypervisor to pass additional information to the guest
/// kernel. Information will be returned in the eax, ebx, ecx and edx registers by the physical CPU.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CpuId {
    /// Leaf - A category of information requested from cpuid
    pub function: u32,
    /// Subleaf - A record within the chosen category
    pub index: u32,
    /// Preserve flags for KVM
    pub flags: u32,
    pub cpuid: CpuidResult,
}

/// Container for list of cpu id entries
pub struct CpuIds {
    pub cpu_id_entries: Vec<CpuId>,
}

/// A single row in the VM's interrupt routing table
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IrqRoute {
    /// Global System Interrupt number.
    /// Devices don't talk directly to the interrupt controller. They signal an IRQ FD Event.
    /// GSI N means pin N
    pub gsi: u32,
    /// Where that interrupt is delivered
    pub source: IrqSource,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum IrqSource {
    Irqchip {
        chip: IrqSourceChip,
        /// Interrupt lines. Think of this as doorbell button of each device, wired to the front desk.
        pin: u32,
    },
}

/// The source chip of an `IrqSource`
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum IrqSourceChip {
    /// Legacy, for early boot
    PicPrimary,
    /// Legacy, chained to the primary
    PicSecondary,
    /// Modern
    Ioapic,
}

ioctl_io_nr!(KVM_GET_API_VERSION, KVMIO, 0x00);
ioctl_io_nr!(KVM_GET_VCPU_MMAP_SIZE, KVMIO, 0x04);
