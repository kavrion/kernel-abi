//! kernel-abi: the Linux userspace ABI contract used by kernel.
//!
//! This crate is intentionally dependency-free and `no_std`. It contains the
//! syscall numbers, error codes, flag types and `repr(C)` structs that
//! userland and the kernel agree on.
//!
//! Design rules:
//! - Never break userspace: add, do not change.
//! - `repr(C)` everywhere a struct crosses the syscall boundary.
//! - Tests assert sizes/offsets against the Linux x86_64 ABI.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

pub mod caps;
pub mod errno;
pub mod flags;
pub mod identity;
pub mod mount;
pub mod quota;
pub mod seccomp;
pub mod signal;
pub mod socket;
pub mod statfs;
pub mod structs;
pub mod syscall;
pub mod time;
pub mod types;

pub use errno::{Errno, Result};
pub use structs::CloneArgs;
pub use types::{Gid, Ino, Mode, Off, Pid, Size, SyscallResult, Uid};
