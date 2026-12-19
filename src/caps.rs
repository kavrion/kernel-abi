//! Linux capabilities (x86_64 ABI): numbers, version and `capget`/`capset`.
//!
//! The constants use the Linux names and values, so userspace headers and
//! `capget`/`capset` agree bit for bit. `CAP_LAST_CAP` is the highest
//! capability the kernel knows; the process model keeps a bit per capability
//! up to and including it.
//!
//! `LINUX_CAPABILITY_VERSION_3` describes the effective format: capabilities
//! 0..=31 travel in the first [`CapUserData`] entry and 32..=63 in the second
//! one. Callers pass a two-entry array even when the high word is zero.

/// Highest capability number known by this ABI.
pub const CAP_LAST_CAP: u32 = 40;

/// `CAP_CHOWN`: bypass file ownership checks for `chown`.
pub const CAP_CHOWN: u32 = 0;
/// `CAP_DAC_OVERRIDE`: bypass file read, write and execute permission checks.
pub const CAP_DAC_OVERRIDE: u32 = 1;
/// `CAP_DAC_READ_SEARCH`: bypass file read and directory search checks.
pub const CAP_DAC_READ_SEARCH: u32 = 2;
/// `CAP_FOWNER`: bypass checks that usually require file ownership.
pub const CAP_FOWNER: u32 = 3;
/// `CAP_FSETID`: keep set-user-ID/set-group-ID bits on file changes.
pub const CAP_FSETID: u32 = 4;
/// `CAP_KILL`: send signals to any process.
pub const CAP_KILL: u32 = 5;
/// `CAP_SETGID`: change group IDs and supplementary groups.
pub const CAP_SETGID: u32 = 6;
/// `CAP_SETUID`: change user IDs.
pub const CAP_SETUID: u32 = 7;
/// `CAP_SETPCAP`: grant or remove capabilities from other processes.
pub const CAP_SETPCAP: u32 = 8;
/// `CAP_LINUX_IMMUTABLE`: set or clear the immutable and append-only inode
/// flags.
pub const CAP_LINUX_IMMUTABLE: u32 = 9;
/// `CAP_NET_BIND_SERVICE`: bind to ports below 1024.
pub const CAP_NET_BIND_SERVICE: u32 = 10;
/// `CAP_NET_BROADCAST`: send and receive broadcast traffic.
pub const CAP_NET_BROADCAST: u32 = 11;
/// `CAP_NET_ADMIN`: configure interfaces, routing and firewalls.
pub const CAP_NET_ADMIN: u32 = 12;
/// `CAP_NET_RAW`: use raw and packet sockets.
pub const CAP_NET_RAW: u32 = 13;
/// `CAP_IPC_LOCK`: lock memory pages and use huge pages.
pub const CAP_IPC_LOCK: u32 = 14;
/// `CAP_IPC_OWNER`: bypass IPC ownership checks.
pub const CAP_IPC_OWNER: u32 = 15;
/// `CAP_SYS_MODULE`: load and unload kernel modules.
pub const CAP_SYS_MODULE: u32 = 16;
/// `CAP_SYS_RAWIO`: perform raw I/O port and device operations.
pub const CAP_SYS_RAWIO: u32 = 17;
/// `CAP_SYS_CHROOT`: call `chroot`.
pub const CAP_SYS_CHROOT: u32 = 18;
/// `CAP_SYS_PTRACE`: trace arbitrary processes.
pub const CAP_SYS_PTRACE: u32 = 19;
/// `CAP_SYS_PACCT`: configure process accounting.
pub const CAP_SYS_PACCT: u32 = 20;
/// `CAP_SYS_ADMIN`: broad administrative operations.
pub const CAP_SYS_ADMIN: u32 = 21;
/// `CAP_SYS_BOOT`: reboot and load a new kernel image.
pub const CAP_SYS_BOOT: u32 = 22;
/// `CAP_SYS_NICE`: raise scheduling priority and set CPU affinity.
pub const CAP_SYS_NICE: u32 = 23;
/// `CAP_SYS_RESOURCE`: exceed resource limits and quotas.
pub const CAP_SYS_RESOURCE: u32 = 24;
/// `CAP_SYS_TIME`: set the system clock.
pub const CAP_SYS_TIME: u32 = 25;
/// `CAP_SYS_TTY_CONFIG`: configure terminal devices.
pub const CAP_SYS_TTY_CONFIG: u32 = 26;
/// `CAP_MKNOD`: create device nodes.
pub const CAP_MKNOD: u32 = 27;
/// `CAP_LEASE`: take file leases.
pub const CAP_LEASE: u32 = 28;
/// `CAP_AUDIT_WRITE`: write audit records.
pub const CAP_AUDIT_WRITE: u32 = 29;
/// `CAP_AUDIT_CONTROL`: configure the audit subsystem.
pub const CAP_AUDIT_CONTROL: u32 = 30;
/// `CAP_SETFCAP`: set file capabilities.
pub const CAP_SETFCAP: u32 = 31;
/// `CAP_MAC_OVERRIDE`: override mandatory access control policies.
pub const CAP_MAC_OVERRIDE: u32 = 32;
/// `CAP_MAC_ADMIN`: configure mandatory access control policies.
pub const CAP_MAC_ADMIN: u32 = 33;
/// `CAP_SYSLOG`: inspect kernel logs and query process state.
pub const CAP_SYSLOG: u32 = 34;
/// `CAP_WAKE_ALARM`: arm timers that wake the system.
pub const CAP_WAKE_ALARM: u32 = 35;
/// `CAP_BLOCK_SUSPEND`: block system suspend.
pub const CAP_BLOCK_SUSPEND: u32 = 36;
/// `CAP_AUDIT_READ`: read audit records through multicast netlink.
pub const CAP_AUDIT_READ: u32 = 37;
/// `CAP_PERFMON`: use performance monitoring facilities.
pub const CAP_PERFMON: u32 = 38;
/// `CAP_BPF`: load eBPF programs and maps.
pub const CAP_BPF: u32 = 39;
/// `CAP_CHECKPOINT_RESTORE`: checkpoint and restore processes.
pub const CAP_CHECKPOINT_RESTORE: u32 = 40;

/// `LINUX_CAPABILITY_VERSION_1`: one 32-bit word per capability set.
pub const LINUX_CAPABILITY_VERSION_1: u32 = 0x1998_0330;
/// `LINUX_CAPABILITY_VERSION_2`: two 32-bit words per capability set
/// (deprecated in Linux in favour of version 3).
pub const LINUX_CAPABILITY_VERSION_2: u32 = 0x2007_1026;
/// `LINUX_CAPABILITY_VERSION_3`: two 32-bit words per capability set.
pub const LINUX_CAPABILITY_VERSION_3: u32 = 0x2008_0522;

/// Number of [`CapUserData`] entries used by `version`.
///
/// Versions 2 and 3 both carry two entries; version 1 only carries the low
/// 32 capability bits. Unknown versions return `None`.
pub const fn capability_data_entries(version: u32) -> Option<usize> {
    match version {
        LINUX_CAPABILITY_VERSION_1 => Some(1),
        LINUX_CAPABILITY_VERSION_2 | LINUX_CAPABILITY_VERSION_3 => Some(2),
        _ => None,
    }
}

/// `struct __user_cap_header_struct`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CapUserHeader {
    pub version: u32,
    pub pid: i32,
}

/// `struct __user_cap_data_struct`.
///
/// Version 3 uses two entries: word 0 holds capabilities 0..=31 and word 1
/// holds 32..=63.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CapUserData {
    pub effective: u32,
    pub permitted: u32,
    pub inheritable: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};

    #[test]
    fn capability_numbers_match_linux() {
        assert_eq!(CAP_LAST_CAP, 40);
        assert_eq!(CAP_CHOWN, 0);
        assert_eq!(CAP_SETUID, 7);
        assert_eq!(CAP_NET_BIND_SERVICE, 10);
        assert_eq!(CAP_SYS_ADMIN, 21);
        assert_eq!(CAP_MKNOD, 27);
        assert_eq!(CAP_PERFMON, 38);
        assert_eq!(CAP_BPF, 39);
        assert_eq!(CAP_CHECKPOINT_RESTORE, 40);
        assert_eq!(LINUX_CAPABILITY_VERSION_1, 0x1998_0330);
        assert_eq!(LINUX_CAPABILITY_VERSION_2, 0x2007_1026);
        assert_eq!(LINUX_CAPABILITY_VERSION_3, 0x2008_0522);
        assert_eq!(capability_data_entries(LINUX_CAPABILITY_VERSION_1), Some(1));
        assert_eq!(capability_data_entries(LINUX_CAPABILITY_VERSION_2), Some(2));
        assert_eq!(capability_data_entries(LINUX_CAPABILITY_VERSION_3), Some(2));
        assert_eq!(capability_data_entries(0x2008_0521), None);
    }

    #[test]
    fn user_header_layout_is_eight_bytes() {
        assert_eq!(size_of::<CapUserHeader>(), 8);
        assert_eq!(align_of::<CapUserHeader>(), 4);
        assert_eq!(offset_of!(CapUserHeader, version), 0);
        assert_eq!(offset_of!(CapUserHeader, pid), 4);
    }

    #[test]
    fn user_data_layout_is_twelve_bytes() {
        assert_eq!(size_of::<CapUserData>(), 12);
        assert_eq!(align_of::<CapUserData>(), 4);
        assert_eq!(offset_of!(CapUserData, effective), 0);
        assert_eq!(offset_of!(CapUserData, permitted), 4);
        assert_eq!(offset_of!(CapUserData, inheritable), 8);
    }
}
