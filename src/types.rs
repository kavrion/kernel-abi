//! Basic ABI scalar types.
//!
//! Newtypes keep syscall arguments from being mixed up at compile time.

use crate::errno::Result;

macro_rules! id_type {
    ($name:ident, $ty:ty) => {
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
        pub struct $name(pub $ty);

        impl $name {
            pub const fn new(value: $ty) -> Self {
                Self(value)
            }

            pub const fn get(self) -> $ty {
                self.0
            }
        }
    };
}

id_type!(Pid, i32);
id_type!(Uid, u32);
id_type!(Gid, u32);
id_type!(Mode, u32);
id_type!(Dev, u64);
id_type!(Ino, u64);
id_type!(Off, i64);
id_type!(Size, usize);
id_type!(ClockId, i32);

/// A syscall returns either a non-negative value or `-errno`.
pub type SyscallResult<T = usize> = Result<T>;

/// Standard file descriptors.
pub const STDIN_FILENO: i32 = 0;
pub const STDOUT_FILENO: i32 = 1;
pub const STDERR_FILENO: i32 = 2;

/// `AT_*` constants used by *at syscalls.
pub mod at {
    pub const FDCWD: i32 = -100;
    pub const SYMLINK_NOFOLLOW: i32 = 0x100;
    pub const REMOVEDIR: i32 = 0x200;
    pub const SYMLINK_FOLLOW: i32 = 0x400;
    pub const EMPTY_PATH: i32 = 0x1000;
}

/// `SEEK_*` constants.
pub mod seek {
    pub const SET: i32 = 0;
    pub const CUR: i32 = 1;
    pub const END: i32 = 2;
    pub const DATA: i32 = 3;
    pub const HOLE: i32 = 4;
}

/// `W*` wait options.
pub mod wait {
    pub const NOHANG: i32 = 1;
    pub const UNTRACED: i32 = 2;
    pub const CONTINUED: i32 = 8;
}

/// `RENAME_*` flags.
pub mod rename {
    pub const NOREPLACE: u32 = 1;
    pub const EXCHANGE: u32 = 2;
    pub const WHITEOUT: u32 = 4;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newtypes_are_transparent() {
        assert_eq!(core::mem::size_of::<Pid>(), core::mem::size_of::<i32>());
        assert_eq!(Pid::new(7).get(), 7);
        assert_eq!(Uid::new(1000).get(), 1000);
    }

    #[test]
    fn at_constants_match_linux() {
        assert_eq!(at::FDCWD, -100);
        assert_eq!(at::EMPTY_PATH, 0x1000);
        assert_eq!(at::SYMLINK_NOFOLLOW, 0x100);
    }
}
