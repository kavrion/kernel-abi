//! Userspace ABI flag types.
//!
//! Kept as explicit newtypes instead of macros at call sites so the compiler
//! can catch accidental mixing of different flag domains.

macro_rules! flags {
    ($name:ident, $ty:ty, [$($flag:ident = $value:expr),* $(,)?]) => {
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
        pub struct $name(pub $ty);

        impl $name {
            $(pub const $flag: Self = Self($value);)*

            pub const fn empty() -> Self {
                Self(0)
            }

            pub const fn bits(self) -> $ty {
                self.0
            }

            pub const fn contains(self, other: Self) -> bool {
                (self.0 & other.0) == other.0
            }

            pub const fn union(self, other: Self) -> Self {
                Self(self.0 | other.0)
            }

            pub const fn intersection(self, other: Self) -> Self {
                Self(self.0 & other.0)
            }
        }

        impl core::ops::BitOr for $name {
            type Output = Self;
            fn bitor(self, rhs: Self) -> Self {
                Self(self.0 | rhs.0)
            }
        }

        impl core::ops::BitOrAssign for $name {
            fn bitor_assign(&mut self, rhs: Self) {
                self.0 |= rhs.0;
            }
        }

        impl core::ops::BitAnd for $name {
            type Output = Self;
            fn bitand(self, rhs: Self) -> Self {
                Self(self.0 & rhs.0)
            }
        }
    };
}

flags!(
    OpenFlags,
    u32,
    [
        RDONLY = 0o0,
        WRONLY = 0o1,
        RDWR = 0o2,
        CREAT = 0o100,
        EXCL = 0o200,
        TRUNC = 0o1000,
        APPEND = 0o2000,
        NONBLOCK = 0o4000,
        DSYNC = 0o10000,
        DIRECT = 0o40000,
        DIRECTORY = 0o200000,
        NOFOLLOW = 0o400000,
        CLOEXEC = 0o2000000,
        SYNC = 0o4010000,
        PATH = 0o10000000,
        TMPFILE = 0o20200000,
    ]
);

flags!(AccessMode, u32, [READ = 4, WRITE = 2, EXEC = 1, F_OK = 0,]);

flags!(
    MapFlags,
    u32,
    [
        SHARED = 0x01,
        PRIVATE = 0x02,
        FIXED = 0x10,
        ANONYMOUS = 0x20,
        GROWSDOWN = 0x0100,
        DENYWRITE = 0x0800,
        EXECUTABLE = 0x1000,
        LOCKED = 0x2000,
        NORESERVE = 0x4000,
        POPULATE = 0x8000,
        NONBLOCK = 0x10000,
        STACK = 0x20000,
        HUGETLB = 0x40000,
        SYNC = 0x80000,
        FIXED_NOREPLACE = 0x100000,
    ]
);

flags!(
    ProtFlags,
    u32,
    [
        NONE = 0,
        READ = 1,
        WRITE = 2,
        EXEC = 4,
        GROWSDOWN = 0x01000000,
        GROWSUP = 0x02000000,
    ]
);

flags!(
    CloneFlags,
    u64,
    [
        VM = 0x00000100,
        FS = 0x00000200,
        FILES = 0x00000400,
        SIGHAND = 0x00000800,
        PIDFD = 0x00001000,
        PTRACE = 0x00002000,
        VFORK = 0x00004000,
        PARENT = 0x00008000,
        THREAD = 0x00010000,
        NEWNS = 0x00020000,
        NEWUTS = 0x04000000,
        NEWIPC = 0x08000000,
        NEWUSER = 0x10000000,
        NEWPID = 0x20000000,
        NEWNET = 0x40000000,
        NEWCGROUP = 0x02000000,
        IO = 0x80000000,
        CLEAR_SIGHAND = 0x100000000,
        NEWTIME = 0x00000080,
    ]
);

flags!(
    StatxMask,
    u32,
    [
        TYPE = 0x001,
        MODE = 0x002,
        NLINK = 0x004,
        UID = 0x008,
        GID = 0x010,
        ATIME = 0x020,
        MTIME = 0x040,
        CTIME = 0x080,
        INO = 0x100,
        SIZE = 0x200,
        BLOCKS = 0x400,
        BASIC_STATS = 0x7ff,
        BTIME = 0x800,
        MNT_ID = 0x1000,
        DIOALIGN = 0x2000,
        MNT_ID_UNIQUE = 0x4000,
    ]
);

flags!(
    EpollFlags,
    u32,
    [
        IN = 0x0001,
        PRI = 0x0002,
        OUT = 0x0004,
        ERR = 0x0008,
        HUP = 0x0010,
        NVAL = 0x0020,
        RDNORM = 0x0040,
        RDBAND = 0x0080,
        WRNORM = 0x0100,
        WRBAND = 0x0200,
        MSG = 0x0400,
        RDHUP = 0x2000,
        EXCLUSIVE = 1 << 28,
        WAKEUP = 1 << 29,
        ONESHOT = 1 << 30,
        ET = 1 << 31,
    ]
);

flags!(
    FutexFlags,
    u32,
    [
        WAIT = 0,
        WAKE = 1,
        FD = 2,
        REQUEUE = 3,
        CMP_REQUEUE = 4,
        WAKE_OP = 5,
        LOCK_PI = 6,
        UNLOCK_PI = 7,
        TRYLOCK_PI = 8,
        WAIT_BITSET = 9,
        WAKE_BITSET = 10,
        WAIT_REQUEUE_PI = 11,
        CMP_REQUEUE_PI = 12,
        PRIVATE_FLAG = 128,
        CLOCK_REALTIME = 256,
    ]
);

/// Extended-attribute (`xattr`) flag bits and size limits.
///
/// The values match the Linux x86_64 ABI used by the `*xattr` syscalls.
pub mod xattr {
    /// Fail with `EEXIST` when the attribute already exists.
    pub const CREATE: u32 = 1;
    /// Fail with `ENODATA` when the attribute does not exist.
    pub const REPLACE: u32 = 2;
    /// Maximum accepted attribute name length (`XATTR_NAME_MAX`).
    pub const NAME_MAX: usize = 255;
    /// Maximum accepted attribute value size (`XATTR_SIZE_MAX`, 64 KiB).
    pub const SIZE_MAX: usize = 64 * 1024;
    /// Maximum accepted attribute listing size (`XATTR_LIST_MAX`, 64 KiB).
    pub const LIST_MAX: usize = 64 * 1024;
}

/// `setxattr` flag: fail with `EEXIST` when the attribute already exists.
pub const XATTR_CREATE: u32 = xattr::CREATE;
/// `setxattr` flag: fail with `ENODATA` when the attribute does not exist.
pub const XATTR_REPLACE: u32 = xattr::REPLACE;
/// Maximum accepted attribute name length (`XATTR_NAME_MAX`).
pub const XATTR_NAME_MAX: usize = xattr::NAME_MAX;
/// Maximum accepted attribute value size (`XATTR_SIZE_MAX`, 64 KiB).
pub const XATTR_SIZE_MAX: usize = xattr::SIZE_MAX;
/// Maximum accepted attribute listing size (`XATTR_LIST_MAX`, 64 KiB).
pub const XATTR_LIST_MAX: usize = xattr::LIST_MAX;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_union_and_contains() {
        let flags = OpenFlags::CREAT | OpenFlags::WRONLY | OpenFlags::TRUNC;
        assert!(flags.contains(OpenFlags::CREAT));
        assert!(flags.contains(OpenFlags::WRONLY));
        assert!(!flags.contains(OpenFlags::APPEND));
        assert_eq!(flags.bits(), 0o1 | 0o100 | 0o1000);
    }

    #[test]
    fn clone_constants() {
        assert_eq!(CloneFlags::VM.bits(), 0x100);
        assert_eq!(CloneFlags::NEWNS.bits(), 0x0002_0000);
        assert_eq!(CloneFlags::NEWCGROUP.bits(), 0x0200_0000);
        assert_eq!(CloneFlags::NEWUTS.bits(), 0x0400_0000);
        assert_eq!(CloneFlags::NEWIPC.bits(), 0x0800_0000);
        assert_eq!(CloneFlags::NEWUSER.bits(), 0x1000_0000);
        assert_eq!(CloneFlags::NEWPID.bits(), 0x20000000);
        assert_eq!(CloneFlags::NEWNET.bits(), 0x4000_0000);
        assert_eq!(CloneFlags::NEWTIME.bits(), 0x0000_0080);
    }

    #[test]
    fn statx_mask_covers_the_linux_basic_stats() {
        assert_eq!(StatxMask::BASIC_STATS.bits(), 0x7ff);
        assert!(StatxMask::BASIC_STATS.contains(StatxMask::TYPE));
        assert!(StatxMask::BASIC_STATS.contains(StatxMask::SIZE));
        assert!(!StatxMask::BASIC_STATS.contains(StatxMask::BTIME));
    }

    #[test]
    fn xattr_constants_match_linux() {
        assert_eq!(XATTR_CREATE, 1);
        assert_eq!(XATTR_REPLACE, 2);
        assert_eq!(XATTR_NAME_MAX, 255);
        assert_eq!(XATTR_SIZE_MAX, 64 * 1024);
        assert_eq!(XATTR_LIST_MAX, 64 * 1024);
        assert_eq!(xattr::CREATE, XATTR_CREATE);
        assert_eq!(xattr::REPLACE, XATTR_REPLACE);
    }
}
