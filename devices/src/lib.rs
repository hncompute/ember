mod bus;
mod irqchip;
mod serial;

pub use self::bus::Bus;
pub use self::bus::BusDevice;
pub use self::irqchip::KvmKernelIrqChip;
pub use self::serial::SerialHardware;
pub use self::serial::SerialParameters;
pub use self::serial::SerialType;

/// Think of this like a front desk for a busy worker (CPU) that notifies the worker when there is
/// ready data.
pub trait IrqChip: Send + Sync {}

pub trait IrqChipX8664: IrqChip {}
