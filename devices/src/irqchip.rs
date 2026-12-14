use std::sync::{Arc, Mutex};

use hypervisor::{IrqRoute, KvmVcpu, KvmVm};

/// IrqChip implementation for when KVM emulates the entire IRQ chip
/// This implementation will use the KVM API to create and configure the in-kernel irqchip
pub struct KvmKernelIrqChip {
    pub vm: Arc<KvmVm>,
    pub vcpus: Mutex<Vec<Option<Arc<KvmVcpu>>>>,
    // Routes tell KVM where to deliver an interrupt raised by a virtual device
    pub routes: Mutex<Vec<IrqRoute>>,
}
