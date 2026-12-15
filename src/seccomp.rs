//! Linux seccomp ABI: constants and `repr(C)` structures for `seccomp(2)`.
//!
//! Classic BPF filter programs use [`SockFilter`] (8 bytes on x86_64), passed
//! through the [`SockFprog`] pointer wrapper. [`SeccompData`] is the read-only
//! data block visible to a filter: syscall number, audit architecture,
//! instruction pointer and six 64-bit arguments.

/// `AUDIT_ARCH_X86_64`: x86_64 little-endian audit architecture value.
pub const AUDIT_ARCH_X86_64: u32 = 0xC000_003E;
/// Maximum number of classic BPF instructions accepted by seccomp.
pub const BPF_MAXINSNS: usize = 4096;
/// Size of the seccomp data block in bytes.
pub const SECCOMP_DATA_SIZE: u32 = 64;

/// `SECCOMP_SET_MODE_STRICT` operation.
pub const SECCOMP_SET_MODE_STRICT: u32 = 0;
/// `SECCOMP_SET_MODE_FILTER` operation.
pub const SECCOMP_SET_MODE_FILTER: u32 = 1;
/// `SECCOMP_GET_ACTION_AVAIL` operation.
pub const SECCOMP_GET_ACTION_AVAIL: u32 = 2;
/// `SECCOMP_GET_NOTIF_SIZES` operation.
pub const SECCOMP_GET_NOTIF_SIZES: u32 = 3;

/// `SECCOMP_FILTER_FLAG_TSYNC`: synchronize the filter across the thread group.
pub const SECCOMP_FILTER_FLAG_TSYNC: u32 = 1 << 0;
/// `SECCOMP_FILTER_FLAG_LOG`: request logging of filter decisions.
pub const SECCOMP_FILTER_FLAG_LOG: u32 = 1 << 1;
/// `SECCOMP_FILTER_FLAG_SPEC_ALLOW`: disable spectre mitigations for the filter.
pub const SECCOMP_FILTER_FLAG_SPEC_ALLOW: u32 = 1 << 2;
/// `SECCOMP_FILTER_FLAG_NEW_LISTENER`: return a user-notification fd.
pub const SECCOMP_FILTER_FLAG_NEW_LISTENER: u32 = 1 << 3;
/// `SECCOMP_FILTER_FLAG_TSYNC_ESRCH`: report `ESRCH` on a vanished TSYNC thread.
pub const SECCOMP_FILTER_FLAG_TSYNC_ESRCH: u32 = 1 << 4;

/// Action base mask (`SECCOMP_RET_ACTION_FULL`).
pub const SECCOMP_RET_ACTION_FULL: u32 = 0xFFFF_0000;
/// Action data mask (`SECCOMP_RET_DATA`).
pub const SECCOMP_RET_DATA: u32 = 0x0000_FFFF;
/// Kill the whole thread group.
pub const SECCOMP_RET_KILL_PROCESS: u32 = 0x8000_0000;
/// Kill only the calling thread.
pub const SECCOMP_RET_KILL_THREAD: u32 = 0x0000_0000;
/// Deliver `SIGSYS` (trap).
pub const SECCOMP_RET_TRAP: u32 = 0x0003_0000;
/// Return `-data` as the syscall result.
pub const SECCOMP_RET_ERRNO: u32 = 0x0005_0000;
/// Notify a ptrace tracer (not implemented).
pub const SECCOMP_RET_TRACE: u32 = 0x7FF0_0000;
/// Allow the syscall and log its use.
pub const SECCOMP_RET_LOG: u32 = 0x7FFC_0000;
/// Allow the syscall.
pub const SECCOMP_RET_ALLOW: u32 = 0x7FFF_0000;
/// Delegated user notification (not implemented).
pub const SECCOMP_RET_USER_NOTIF: u32 = 0x7FC0_0000;

/// Classic BPF instruction (`struct sock_filter`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SockFilter {
    pub code: u16,
    pub jt: u8,
    pub jf: u8,
    pub k: u32,
}

/// Classic BPF program descriptor (`struct sock_fprog`) as passed by pointer.
///
/// On x86_64 the pointer follows the 16-bit length with six bytes of padding;
/// modelling `filter` as a `u64` keeps the exact size, alignment and offset
/// without introducing a raw pointer in `kernel-abi`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SockFprog {
    pub len: u16,
    pub filter: u64,
}

/// Data block visible to seccomp filters (`struct seccomp_data`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeccompData {
    pub nr: i32,
    pub arch: u32,
    pub instruction_pointer: u64,
    pub args: [u64; 6],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seccomp_layouts_match_x86_64_linux() {
        assert_eq!(core::mem::size_of::<SockFilter>(), 8);
        assert_eq!(core::mem::offset_of!(SockFilter, code), 0);
        assert_eq!(core::mem::offset_of!(SockFilter, jt), 2);
        assert_eq!(core::mem::offset_of!(SockFilter, jf), 3);
        assert_eq!(core::mem::offset_of!(SockFilter, k), 4);

        assert_eq!(core::mem::size_of::<SockFprog>(), 16);
        assert_eq!(core::mem::offset_of!(SockFprog, len), 0);
        assert_eq!(core::mem::offset_of!(SockFprog, filter), 8);

        assert_eq!(core::mem::size_of::<SeccompData>(), 64);
        assert_eq!(core::mem::offset_of!(SeccompData, nr), 0);
        assert_eq!(core::mem::offset_of!(SeccompData, arch), 4);
        assert_eq!(core::mem::offset_of!(SeccompData, instruction_pointer), 8);
        assert_eq!(core::mem::offset_of!(SeccompData, args), 16);
    }

    #[test]
    fn seccomp_constants_match_linux() {
        assert_eq!(AUDIT_ARCH_X86_64, 0xC000_003E);
        assert_eq!(SECCOMP_SET_MODE_STRICT, 0);
        assert_eq!(SECCOMP_SET_MODE_FILTER, 1);
        assert_eq!(SECCOMP_GET_ACTION_AVAIL, 2);
        assert_eq!(SECCOMP_GET_NOTIF_SIZES, 3);
        assert_eq!(SECCOMP_FILTER_FLAG_TSYNC, 1);
        assert_eq!(SECCOMP_FILTER_FLAG_LOG, 2);
        assert_eq!(SECCOMP_FILTER_FLAG_SPEC_ALLOW, 4);
        assert_eq!(SECCOMP_FILTER_FLAG_NEW_LISTENER, 8);
        assert_eq!(SECCOMP_FILTER_FLAG_TSYNC_ESRCH, 16);
        assert_eq!(SECCOMP_RET_KILL_PROCESS, 0x8000_0000);
        assert_eq!(SECCOMP_RET_KILL_THREAD, 0x0000_0000);
        assert_eq!(SECCOMP_RET_TRAP, 0x0003_0000);
        assert_eq!(SECCOMP_RET_ERRNO, 0x0005_0000);
        assert_eq!(SECCOMP_RET_TRACE, 0x7FF0_0000);
        assert_eq!(SECCOMP_RET_LOG, 0x7FFC_0000);
        assert_eq!(SECCOMP_RET_ALLOW, 0x7FFF_0000);
        assert_eq!(SECCOMP_RET_USER_NOTIF, 0x7FC0_0000);
    }
}
