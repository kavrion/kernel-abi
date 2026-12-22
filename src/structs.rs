//! `repr(C)` structures shared with Linux userspace.
//!
//! Only the fields needed by the target compatibility levels are modelled.
//! Sizes are tested against the x86_64 Linux ABI.

#![allow(non_snake_case)]

/// `struct timespec`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timespec {
    pub tv_sec: i64,
    pub tv_nsec: i64,
}

/// `struct timeval`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timeval {
    pub tv_sec: i64,
    pub tv_usec: i64,
}

/// `struct stat` (x86_64 Linux layout, 144 bytes).
///
/// The field order and padding match the kernel x86_64 ABI so userspace can
/// copy it out verbatim. Timestamps are zero until the VFS tracks them.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stat {
    pub st_dev: u64,
    pub st_ino: u64,
    pub st_nlink: u64,
    pub st_mode: u32,
    pub st_uid: u32,
    pub st_gid: u32,
    pub __pad0: u32,
    pub st_rdev: u64,
    pub st_size: i64,
    pub st_blksize: i64,
    pub st_blocks: i64,
    pub st_atim: Timespec,
    pub st_mtim: Timespec,
    pub st_ctim: Timespec,
    pub __unused: [i64; 3],
}

/// `struct utsname`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UtsName {
    pub sysname: [u8; 65],
    pub nodename: [u8; 65],
    pub release: [u8; 65],
    pub version: [u8; 65],
    pub machine: [u8; 65],
    pub domainname: [u8; 65],
}

impl Default for UtsName {
    fn default() -> Self {
        Self {
            sysname: [0; 65],
            nodename: [0; 65],
            release: [0; 65],
            version: [0; 65],
            machine: [0; 65],
            domainname: [0; 65],
        }
    }
}

/// `struct open_how` for `openat2(2)` (24 bytes on x86_64).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenHow {
    pub flags: u64,
    pub mode: u64,
    pub resolve: u64,
}

/// `struct xattr_args` for the `*xattrat` family (16 bytes on x86_64).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct XattrArgs {
    pub value: u64,
    pub size: u32,
    pub flags: u32,
}

/// `struct iovec` (16 bytes on x86_64).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct IoVec {
    pub iov_base: *mut u8,
    pub iov_len: usize,
}

/// `struct winsize` as returned by `TIOCGWINSZ`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WinSize {
    pub ws_row: u16,
    pub ws_col: u16,
    pub ws_xpixel: u16,
    pub ws_ypixel: u16,
}

/// Kernel `struct termios` ABI on x86_64 (36 bytes: `NCCS = 19`).
///
/// This is the layout exchanged by `TCGETS`/`TCSETS*`; userspace C libraries
/// convert to/from their wider `struct termios` on their own. Speed values live
/// in `termios2` (`TCGETS2`/`TCSETS2`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Termios {
    pub c_iflag: u32,
    pub c_oflag: u32,
    pub c_cflag: u32,
    pub c_lflag: u32,
    pub c_line: u8,
    pub c_cc: [u8; 19],
}

/// `struct pollfd`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PollFd {
    pub fd: i32,
    pub events: i16,
    pub revents: i16,
}

/// `struct itimerspec` (32 bytes on x86_64).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Itimerspec {
    pub it_interval: Timespec,
    pub it_value: Timespec,
}

/// `struct itimerval` (32 bytes on x86_64) used by `getitimer`/`setitimer`.
///
/// Unlike `itimerspec`, both fields are `timeval` values in microseconds.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Itimerval {
    pub it_interval: Timeval,
    pub it_value: Timeval,
}

/// `struct sigevent` (64 bytes on x86_64 Linux).
///
/// `sigev_value` occupies offset 0, `sigev_signo` offset 8, `sigev_notify`
/// offset 12 and the union at offset 16. The union's first word is
/// `sigev_notify_thread_id` (`_sigev_un._tid`); the rest of the union is kept
/// as opaque padding so the kernel never exposes pointer-sized internals.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SigEvent {
    pub sigev_value: u64,
    pub sigev_signo: i32,
    pub sigev_notify: i32,
    pub sigev_notify_thread_id: i32,
    pub __pad: [u64; 5],
}

/// `struct signalfd_siginfo` (128 bytes on x86_64).
///
/// Only the fields needed to report a queued signal are filled; the rest stay
/// zero, matching the `SI_USER` subset this kernel models.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SignalfdSiginfo {
    pub ssi_signo: u32,
    pub ssi_errno: i32,
    pub ssi_code: i32,
    pub ssi_pid: u32,
    pub ssi_uid: u32,
    pub ssi_fd: i32,
    pub ssi_tid: u32,
    pub ssi_band: u32,
    pub ssi_overrun: u32,
    pub ssi_trapno: u32,
    pub ssi_status: i32,
    pub ssi_int: i32,
    pub ssi_ptr: u64,
    pub ssi_utime: u64,
    pub ssi_stime: u64,
    pub ssi_addr: u64,
    pub ssi_addr_lsb: u16,
    pub __pad2: u16,
    pub ssi_syscall: i32,
    pub ssi_call_addr: u64,
    pub ssi_arch: u32,
    pub __pad: [u8; 28],
}

/// `fsid_t`: two 32-bit filesystem identifiers.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fsid {
    pub __val: [i32; 2],
}

/// `struct statfs` (x86_64 Linux layout, 120 bytes).
///
/// `f_type` carries the filesystem magic and the remaining fields report the
/// portable capacity subset this kernel can answer coherently.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Statfs {
    pub f_type: i64,
    pub f_bsize: i64,
    pub f_blocks: u64,
    pub f_bfree: u64,
    pub f_bavail: u64,
    pub f_files: u64,
    pub f_ffree: u64,
    pub f_fsid: Fsid,
    pub f_namelen: i64,
    pub f_frsize: i64,
    pub f_flags: i64,
    pub f_spare: [i64; 4],
}

/// `struct sockaddr_in`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SockaddrIn {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: u32,
    pub sin_zero: [u8; 8],
}

/// `struct sockaddr_nl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SockaddrNl {
    pub nl_family: u16,
    pub nl_pad: u16,
    pub nl_pid: u32,
    pub nl_groups: u32,
}

pub use crate::socket::{CmsgHdr, Ucred};

/// `struct sockaddr_un`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SockaddrUn {
    pub sun_family: u16,
    pub sun_path: [u8; 108],
}

impl Default for SockaddrUn {
    fn default() -> Self {
        Self {
            sun_family: 0,
            sun_path: [0; 108],
        }
    }
}

/// `struct rlimit`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rlimit {
    pub rlim_cur: u64,
    pub rlim_max: u64,
}

/// `struct statx_timestamp`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatxTimestamp {
    pub tv_sec: i64,
    pub tv_nsec: u32,
    pub __reserved: i32,
}

/// `struct statx` (x86_64 Linux layout, 256 bytes).
///
/// The fields up to `stx_mnt_id` match the stable Linux layout. Newer kernels
/// reuse the first words of `__spare` for direct-I/O and atomic-write metadata;
/// this kernel reports them as zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Statx {
    pub stx_mask: u32,
    pub stx_blksize: u32,
    pub stx_attributes: u64,
    pub stx_nlink: u32,
    pub stx_uid: u32,
    pub stx_gid: u32,
    pub stx_mode: u16,
    pub __spare0: [u16; 1],
    pub stx_ino: u64,
    pub stx_size: u64,
    pub stx_blocks: u64,
    pub stx_attributes_mask: u64,
    pub stx_atime: StatxTimestamp,
    pub stx_btime: StatxTimestamp,
    pub stx_ctime: StatxTimestamp,
    pub stx_mtime: StatxTimestamp,
    pub stx_rdev_major: u32,
    pub stx_rdev_minor: u32,
    pub stx_dev_major: u32,
    pub stx_dev_minor: u32,
    pub stx_mnt_id: u64,
    pub __spare: [u64; 13],
}

/// `struct epoll_event` (packed on x86_64).
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EpollEvent {
    pub events: u32,
    pub data: u64,
}

/// `struct clone_args` (x86_64 Linux layout, 88 bytes).
///
/// `clone3(args, size)` accepts the three historical sizes exposed as
/// [`CloneArgs::SIZE_VER0`], [`CloneArgs::SIZE_VER1`] and
/// [`CloneArgs::SIZE_VER2`]; shorter requests leave the trailing fields zero.
/// All fields are `u64` in the kernel ABI, even when userspace passes a
/// pointer or a descriptor number.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CloneArgs {
    pub flags: u64,
    pub pidfd: u64,
    pub child_tid: u64,
    pub parent_tid: u64,
    pub exit_signal: u64,
    pub stack: u64,
    pub stack_size: u64,
    pub tls: u64,
    pub set_tid: u64,
    pub set_tid_size: u64,
    pub cgroup: u64,
}

impl CloneArgs {
    /// `CLONE_ARGS_SIZE_VER0`: Linux 5.3, ends after `tls`.
    pub const SIZE_VER0: usize = 64;
    /// `CLONE_ARGS_SIZE_VER1`: Linux 5.5, adds `set_tid`/`set_tid_size`.
    pub const SIZE_VER1: usize = 80;
    /// `CLONE_ARGS_SIZE_VER2`: Linux 5.7, adds `cgroup`; current size.
    pub const SIZE_VER2: usize = 88;
}

/// A directory entry as returned by `getdents64`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinuxDirent64 {
    pub d_ino: u64,
    pub d_off: i64,
    pub d_reclen: u16,
    pub d_type: u8,
    pub d_name: [u8; 0],
}

/// A directory entry as returned by the legacy `getdents` (x86_64).
///
/// The record has an 18-byte header and a NUL-terminated name padded to an
/// eight-byte boundary. `d_name` is a flexible array member, so the struct size
/// only covers the aligned header.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinuxDirent {
    pub d_ino: u64,
    pub d_off: u64,
    pub d_reclen: u16,
    pub d_name: [u8; 0],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timespec_layout() {
        assert_eq!(core::mem::size_of::<Timespec>(), 16);
        assert_eq!(core::mem::align_of::<Timespec>(), 8);
        assert_eq!(core::mem::offset_of!(Timespec, tv_sec), 0);
        assert_eq!(core::mem::offset_of!(Timespec, tv_nsec), 8);
    }

    #[test]
    fn stat_layout() {
        use core::mem::{align_of, offset_of, size_of};

        assert_eq!(size_of::<Stat>(), 144);
        assert_eq!(align_of::<Stat>(), 8);
        assert_eq!(offset_of!(Stat, st_dev), 0);
        assert_eq!(offset_of!(Stat, st_ino), 8);
        assert_eq!(offset_of!(Stat, st_nlink), 16);
        assert_eq!(offset_of!(Stat, st_mode), 24);
        assert_eq!(offset_of!(Stat, st_uid), 28);
        assert_eq!(offset_of!(Stat, st_gid), 32);
        assert_eq!(offset_of!(Stat, __pad0), 36);
        assert_eq!(offset_of!(Stat, st_rdev), 40);
        assert_eq!(offset_of!(Stat, st_size), 48);
        assert_eq!(offset_of!(Stat, st_blksize), 56);
        assert_eq!(offset_of!(Stat, st_blocks), 64);
        assert_eq!(offset_of!(Stat, st_atim), 72);
        assert_eq!(offset_of!(Stat, st_mtim), 88);
        assert_eq!(offset_of!(Stat, st_ctim), 104);
        assert_eq!(offset_of!(Stat, __unused), 120);
    }

    #[test]
    fn stat_default_is_zero() {
        let stat = Stat::default();
        assert_eq!(stat.st_mode, 0);
        assert_eq!(stat.st_size, 0);
        assert_eq!(stat.st_atim, Timespec::ZERO);
        assert_eq!(stat.__unused, [0; 3]);
    }

    #[test]
    fn utsname_layout() {
        assert_eq!(core::mem::size_of::<UtsName>(), 390);
    }

    #[test]
    fn open_how_and_xattr_args_layout() {
        use core::mem::{align_of, offset_of, size_of};

        assert_eq!(size_of::<OpenHow>(), 24);
        assert_eq!(align_of::<OpenHow>(), 8);
        assert_eq!(offset_of!(OpenHow, flags), 0);
        assert_eq!(offset_of!(OpenHow, mode), 8);
        assert_eq!(offset_of!(OpenHow, resolve), 16);

        assert_eq!(size_of::<XattrArgs>(), 16);
        assert_eq!(align_of::<XattrArgs>(), 8);
        assert_eq!(offset_of!(XattrArgs, value), 0);
        assert_eq!(offset_of!(XattrArgs, size), 8);
        assert_eq!(offset_of!(XattrArgs, flags), 12);
    }

    #[test]
    fn iovec_layout() {
        assert_eq!(core::mem::size_of::<IoVec>(), 16);
        assert_eq!(core::mem::offset_of!(IoVec, iov_len), 8);
    }

    #[test]
    fn winsize_layout() {
        use core::mem::offset_of;

        assert_eq!(core::mem::size_of::<WinSize>(), 8);
        assert_eq!(core::mem::align_of::<WinSize>(), 2);
        assert_eq!(offset_of!(WinSize, ws_row), 0);
        assert_eq!(offset_of!(WinSize, ws_col), 2);
        assert_eq!(offset_of!(WinSize, ws_xpixel), 4);
        assert_eq!(offset_of!(WinSize, ws_ypixel), 6);
    }

    #[test]
    fn termios_layout() {
        use core::mem::{align_of, offset_of, size_of};

        assert_eq!(size_of::<Termios>(), 36);
        assert_eq!(align_of::<Termios>(), 4);
        assert_eq!(offset_of!(Termios, c_iflag), 0);
        assert_eq!(offset_of!(Termios, c_oflag), 4);
        assert_eq!(offset_of!(Termios, c_cflag), 8);
        assert_eq!(offset_of!(Termios, c_lflag), 12);
        assert_eq!(offset_of!(Termios, c_line), 16);
        assert_eq!(offset_of!(Termios, c_cc), 17);
    }

    #[test]
    fn pollfd_layout() {
        assert_eq!(core::mem::size_of::<PollFd>(), 8);
    }

    #[test]
    fn itimerspec_layout() {
        use core::mem::{align_of, offset_of, size_of};

        assert_eq!(size_of::<Itimerspec>(), 32);
        assert_eq!(align_of::<Itimerspec>(), 8);
        assert_eq!(offset_of!(Itimerspec, it_interval), 0);
        assert_eq!(offset_of!(Itimerspec, it_value), 16);

        assert_eq!(size_of::<SigEvent>(), 64);
        assert_eq!(align_of::<SigEvent>(), 8);
        assert_eq!(offset_of!(SigEvent, sigev_value), 0);
        assert_eq!(offset_of!(SigEvent, sigev_signo), 8);
        assert_eq!(offset_of!(SigEvent, sigev_notify), 12);
        assert_eq!(offset_of!(SigEvent, sigev_notify_thread_id), 16);
        assert_eq!(offset_of!(SigEvent, __pad), 24);

        assert_eq!(size_of::<Itimerval>(), 32);
        assert_eq!(align_of::<Itimerval>(), 8);
        assert_eq!(offset_of!(Itimerval, it_interval), 0);
        assert_eq!(offset_of!(Itimerval, it_value), 16);
    }

    #[test]
    fn signalfd_siginfo_layout() {
        use core::mem::{align_of, offset_of, size_of};

        assert_eq!(size_of::<SignalfdSiginfo>(), 128);
        assert_eq!(align_of::<SignalfdSiginfo>(), 8);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_signo), 0);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_errno), 4);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_code), 8);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_pid), 12);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_uid), 16);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_fd), 20);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_ptr), 48);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_utime), 56);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_stime), 64);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_addr), 72);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_addr_lsb), 80);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_syscall), 84);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_call_addr), 88);
        assert_eq!(offset_of!(SignalfdSiginfo, ssi_arch), 96);
        assert_eq!(offset_of!(SignalfdSiginfo, __pad), 100);
    }

    #[test]
    fn statfs_layout() {
        use core::mem::{align_of, offset_of, size_of};

        assert_eq!(size_of::<Statfs>(), 120);
        assert_eq!(align_of::<Statfs>(), 8);
        assert_eq!(offset_of!(Statfs, f_type), 0);
        assert_eq!(offset_of!(Statfs, f_bsize), 8);
        assert_eq!(offset_of!(Statfs, f_blocks), 16);
        assert_eq!(offset_of!(Statfs, f_bfree), 24);
        assert_eq!(offset_of!(Statfs, f_bavail), 32);
        assert_eq!(offset_of!(Statfs, f_files), 40);
        assert_eq!(offset_of!(Statfs, f_ffree), 48);
        assert_eq!(offset_of!(Statfs, f_fsid), 56);
        assert_eq!(offset_of!(Statfs, f_namelen), 64);
        assert_eq!(offset_of!(Statfs, f_frsize), 72);
        assert_eq!(offset_of!(Statfs, f_flags), 80);
        assert_eq!(offset_of!(Statfs, f_spare), 88);
    }

    #[test]
    fn sockaddr_layouts() {
        use core::mem::{offset_of, size_of};

        assert_eq!(size_of::<SockaddrIn>(), 16);
        assert_eq!(size_of::<SockaddrUn>(), 110);
        assert_eq!(size_of::<SockaddrNl>(), 12);
        assert_eq!(offset_of!(SockaddrNl, nl_family), 0);
        assert_eq!(offset_of!(SockaddrNl, nl_pad), 2);
        assert_eq!(offset_of!(SockaddrNl, nl_pid), 4);
        assert_eq!(offset_of!(SockaddrNl, nl_groups), 8);
    }

    #[test]
    fn epoll_event_layout() {
        assert_eq!(core::mem::size_of::<EpollEvent>(), 12);
        assert_eq!(core::mem::align_of::<EpollEvent>(), 1);
    }

    #[test]
    fn statx_layout_is_256_bytes() {
        use core::mem::{align_of, offset_of, size_of};

        assert_eq!(size_of::<Statx>(), 256);
        assert_eq!(align_of::<Statx>(), 8);
        assert_eq!(offset_of!(Statx, stx_mask), 0);
        assert_eq!(offset_of!(Statx, stx_blksize), 4);
        assert_eq!(offset_of!(Statx, stx_attributes), 8);
        assert_eq!(offset_of!(Statx, stx_nlink), 16);
        assert_eq!(offset_of!(Statx, stx_uid), 20);
        assert_eq!(offset_of!(Statx, stx_gid), 24);
        assert_eq!(offset_of!(Statx, stx_mode), 28);
        assert_eq!(offset_of!(Statx, __spare0), 30);
        assert_eq!(offset_of!(Statx, stx_ino), 32);
        assert_eq!(offset_of!(Statx, stx_size), 40);
        assert_eq!(offset_of!(Statx, stx_blocks), 48);
        assert_eq!(offset_of!(Statx, stx_attributes_mask), 56);
        assert_eq!(offset_of!(Statx, stx_atime), 64);
        assert_eq!(offset_of!(Statx, stx_btime), 80);
        assert_eq!(offset_of!(Statx, stx_ctime), 96);
        assert_eq!(offset_of!(Statx, stx_mtime), 112);
        assert_eq!(offset_of!(Statx, stx_rdev_major), 128);
        assert_eq!(offset_of!(Statx, stx_rdev_minor), 132);
        assert_eq!(offset_of!(Statx, stx_dev_major), 136);
        assert_eq!(offset_of!(Statx, stx_dev_minor), 140);
        assert_eq!(offset_of!(Statx, stx_mnt_id), 144);
        assert_eq!(offset_of!(Statx, __spare), 152);
    }

    #[test]
    fn dirent_layouts_use_the_linux_header_sizes() {
        use core::mem::{offset_of, size_of};

        assert_eq!(offset_of!(LinuxDirent64, d_ino), 0);
        assert_eq!(offset_of!(LinuxDirent64, d_off), 8);
        assert_eq!(offset_of!(LinuxDirent64, d_reclen), 16);
        assert_eq!(offset_of!(LinuxDirent64, d_type), 18);
        assert_eq!(offset_of!(LinuxDirent64, d_name), 19);

        assert_eq!(size_of::<LinuxDirent>(), 24);
        assert_eq!(offset_of!(LinuxDirent, d_ino), 0);
        assert_eq!(offset_of!(LinuxDirent, d_off), 8);
        assert_eq!(offset_of!(LinuxDirent, d_reclen), 16);
        assert_eq!(offset_of!(LinuxDirent, d_name), 18);
    }

    #[test]
    fn clone_args_layout_is_the_linux_abi() {
        use core::mem::{align_of, offset_of, size_of};

        assert_eq!(size_of::<CloneArgs>(), CloneArgs::SIZE_VER2);
        assert_eq!(size_of::<CloneArgs>(), 88);
        assert_eq!(align_of::<CloneArgs>(), 8);
        assert_eq!(CloneArgs::SIZE_VER0, 64);
        assert_eq!(CloneArgs::SIZE_VER1, 80);
        assert_eq!(CloneArgs::SIZE_VER2, 88);

        assert_eq!(offset_of!(CloneArgs, flags), 0);
        assert_eq!(offset_of!(CloneArgs, pidfd), 8);
        assert_eq!(offset_of!(CloneArgs, child_tid), 16);
        assert_eq!(offset_of!(CloneArgs, parent_tid), 24);
        assert_eq!(offset_of!(CloneArgs, exit_signal), 32);
        assert_eq!(offset_of!(CloneArgs, stack), 40);
        assert_eq!(offset_of!(CloneArgs, stack_size), 48);
        assert_eq!(offset_of!(CloneArgs, tls), 56);
        assert_eq!(offset_of!(CloneArgs, set_tid), 64);
        assert_eq!(offset_of!(CloneArgs, set_tid_size), 72);
        assert_eq!(offset_of!(CloneArgs, cgroup), 80);
    }

    #[test]
    fn clone_args_versions_end_at_the_expected_field() {
        use core::mem::size_of;

        assert_eq!(
            core::mem::offset_of!(CloneArgs, tls) + size_of::<u64>(),
            CloneArgs::SIZE_VER0
        );
        assert_eq!(
            core::mem::offset_of!(CloneArgs, set_tid_size) + size_of::<u64>(),
            CloneArgs::SIZE_VER1
        );
        assert_eq!(
            core::mem::offset_of!(CloneArgs, cgroup) + size_of::<u64>(),
            CloneArgs::SIZE_VER2
        );
    }
}
