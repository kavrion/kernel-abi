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

/// `struct termios` (x86_64 Linux layout, 60 bytes).
///
/// The kernel only models the fields a line-oriented console needs; the rest of
/// the structure is zeroed.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Termios {
    pub c_iflag: u32,
    pub c_oflag: u32,
    pub c_cflag: u32,
    pub c_lflag: u32,
    pub c_line: u8,
    pub c_cc: [u8; 32],
    pub c_ispeed: u32,
    pub c_ospeed: u32,
}

/// `struct pollfd`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PollFd {
    pub fd: i32,
    pub events: i16,
    pub revents: i16,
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

        assert_eq!(size_of::<Termios>(), 60);
        assert_eq!(align_of::<Termios>(), 4);
        assert_eq!(offset_of!(Termios, c_iflag), 0);
        assert_eq!(offset_of!(Termios, c_oflag), 4);
        assert_eq!(offset_of!(Termios, c_cflag), 8);
        assert_eq!(offset_of!(Termios, c_lflag), 12);
        assert_eq!(offset_of!(Termios, c_line), 16);
        assert_eq!(offset_of!(Termios, c_cc), 17);
        assert_eq!(offset_of!(Termios, c_ispeed), 52);
        assert_eq!(offset_of!(Termios, c_ospeed), 56);
    }

    #[test]
    fn pollfd_layout() {
        assert_eq!(core::mem::size_of::<PollFd>(), 8);
    }

    #[test]
    fn sockaddr_layouts() {
        assert_eq!(core::mem::size_of::<SockaddrIn>(), 16);
        assert_eq!(core::mem::size_of::<SockaddrUn>(), 110);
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
}
