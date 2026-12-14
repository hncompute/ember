use std::os::raw::{c_int, c_uint, c_ulong};

use crate::descriptor::AsRawDescriptor;

pub type IoctlNr = c_ulong;
pub const _IOC_NONE: c_uint = 0;
pub const _IOC_DIRSHIFT: c_uint = 30;
pub const _IOC_TYPESHIFT: c_uint = 8;
pub const _IOC_NRSHIFT: c_uint = 0;
pub const _IOC_SIZESHIFT: c_uint = 16;

/// Declare an ioctl that transfers no data
#[macro_export]
macro_rules! ioctl_io_nr {
    ($name:ident, $ty:expr, $nr:expr) => {
        $crate::ioctl_ioc_nr!($name, $crate::_IOC_NONE, $ty, $nr, 0);
    };
    ($name:ident, $ty:expr, $nr:expr, $($v:ident),+) => {
        $crate::ioctl_ioc_nr!($name, $crate::iotctl::_IOC_NONE, $ty, $nr, 0, $($v),+);
    };
}

/// Declare a constant or a function that returns an ioctl number
#[macro_export]
macro_rules! ioctl_ioc_nr {
    ($name: ident, $dir:expr, $ty:expr, $nr:expr, $size:expr) => {
        #[allow(non_snake_case)]
        /// Constant ioctl request number
        pub const $name: $crate::IoctlNr = $crate::ioctl_expr!($dir, $ty, $nr, $size);
    };
}

/// Declare an expression that calculates an ioctl number
//  31 30 29                       16 15            8 7             0
// ┌─────┬───────────────────────────┬───────────────┬───────────────┐
// │ dir │           size            │     type      │      nr       │
// └─────┴───────────────────────────┴───────────────┴───────────────┘
//  2 bits        14 bits                 8 bits          8 bits
#[macro_export]
macro_rules! ioctl_expr {
    ($dir:expr, $ty:expr, $nr:expr, $size:expr) => {
        ((($dir as $crate::IoctlNr) << $crate::_IOC_DIRSHIFT)
            | (($ty as $crate::IoctlNr) << $crate::_IOC_TYPESHIFT))
            | (($nr as $crate::IoctlNr) << $crate::_IOC_NRSHIFT)
            | (($size as $crate::IoctlNr) << $crate::_IOC_SIZESHIFT)
    };
}

/// Run ioctl with no argument
/// Safe because the caller must determine the safety of the invoked ioctl
pub unsafe fn ioctl<F: AsRawDescriptor>(descriptor: &F, nr: IoctlNr) -> c_int {
    libc::ioctl(descriptor.as_raw_descriptor(), nr, 0)
}
