//! Constants for the new mount API (`fsopen`/`fsconfig`/`fsmount`/`move_mount`).
//!
//! Values match the Linux x86_64 UAPI (`include/uapi/linux/mount.h`). The
//! mount attribute bits are deliberately not the classic `MS_*` bits: they
//! travel in the `ms_flags` argument of `fsmount(2)` and in `mount_setattr(2)`.

/// `fsopen(2)` flag: set close-on-exec on the context descriptor.
pub const FSOPEN_CLOEXEC: u32 = 0x0000_0001;

/// `fsmount(2)` flag: set close-on-exec on the mount descriptor.
pub const FSMOUNT_CLOEXEC: u32 = 0x0000_0001;

/// `open_tree(2)`: clone the mount subtree into a detached tree.
pub const OPEN_TREE_CLONE: u32 = 0x0000_0001;
/// `open_tree(2)`: close-on-exec flag (same value as `O_CLOEXEC`).
pub const OPEN_TREE_CLOEXEC: u32 = 0o2000000;
/// `open_tree(2)`/`mount_setattr(2)`: recurse into child mounts.
pub const AT_RECURSIVE: u32 = 0x0000_8000;
/// `open_tree(2)`/`mount_setattr(2)`: keep a final symlink unresolved.
pub const AT_SYMLINK_NOFOLLOW: u32 = 0x0000_0100;
/// `open_tree(2)`/`mount_setattr(2)`: resolve an empty path through the fd.
pub const AT_EMPTY_PATH: u32 = 0x0000_1000;

/// `struct mount_attr` used by `mount_setattr(2)` on x86_64 Linux.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MountAttr {
    pub attr_set: u64,
    pub attr_clr: u64,
    pub propagation: u64,
    pub userns_fd: u64,
}

/// `move_mount(2)`: follow symlinks in `from_path`.
pub const MOVE_MOUNT_F_SYMLINKS: u32 = 0x0000_0001;
/// `move_mount(2)`: follow automounts in `from_path`.
pub const MOVE_MOUNT_F_AUTOMOUNTS: u32 = 0x0000_0002;
/// `move_mount(2)`: allow an empty `from_path` and use `from_dfd`.
pub const MOVE_MOUNT_F_EMPTY_PATH: u32 = 0x0000_0004;
/// `move_mount(2)`: follow symlinks in `to_path`.
pub const MOVE_MOUNT_T_SYMLINKS: u32 = 0x0000_0010;
/// `move_mount(2)`: follow automounts in `to_path`.
pub const MOVE_MOUNT_T_AUTOMOUNTS: u32 = 0x0000_0020;
/// `move_mount(2)`: allow an empty `to_path` and use `to_dfd`.
pub const MOVE_MOUNT_T_EMPTY_PATH: u32 = 0x0000_0040;
/// `move_mount(2)`: set the mounting group instead of attaching the mount.
pub const MOVE_MOUNT_SET_GROUP: u32 = 0x0000_0100;
/// `move_mount(2)`: attach the mount beneath the current top mount.
pub const MOVE_MOUNT_BENEATH: u32 = 0x0000_0200;

/// Per-mount attributes used by `fsmount(2)` and `mount_setattr(2)`.
pub const MOUNT_ATTR_RDONLY: u32 = 0x0000_0001;
pub const MOUNT_ATTR_NOSUID: u32 = 0x0000_0002;
pub const MOUNT_ATTR_NODEV: u32 = 0x0000_0004;
pub const MOUNT_ATTR_NOEXEC: u32 = 0x0000_0008;
/// Mask of the access-time attribute bits (`RELATIME`/`NOATIME`/`STRICTATIME`).
pub const MOUNT_ATTR_ATIME: u32 = 0x0000_0070;
pub const MOUNT_ATTR_RELATIME: u32 = 0x0000_0000;
pub const MOUNT_ATTR_NOATIME: u32 = 0x0000_0010;
pub const MOUNT_ATTR_STRICTATIME: u32 = 0x0000_0020;
pub const MOUNT_ATTR_NODIRATIME: u32 = 0x0000_0080;
pub const MOUNT_ATTR_IDMAP: u32 = 0x0010_0000;
pub const MOUNT_ATTR_NOSYMFOLLOW: u32 = 0x0020_0000;

/// `fsconfig(2)` commands (Linux `enum fsconfig_command`).
///
/// Note that `SET_PATH_EMPTY = 4`, `SET_FD = 5`, `CMD_CREATE = 6` and
/// `CMD_RECONFIGURE = 7`; the numbered gaps are part of the Linux ABI.
pub mod fsconfig {
    /// Set a boolean mount option: `key` is the option name.
    pub const SET_FLAG: u32 = 0;
    /// Set a string mount option: `key` and `value` are C strings.
    pub const SET_STRING: u32 = 1;
    /// Set a binary mount option: `value` points to `aux` bytes.
    pub const SET_BINARY: u32 = 2;
    /// Set an option whose value is an object referenced by path.
    pub const SET_PATH: u32 = 3;
    /// Like `SET_PATH` but an empty path with `AT_EMPTY_PATH` is allowed.
    pub const SET_PATH_EMPTY: u32 = 4;
    /// Set an option whose value is an object referenced by descriptor.
    pub const SET_FD: u32 = 5;
    /// Realize the superblock in the context.
    pub const CMD_CREATE: u32 = 6;
    /// Reconfigure the already realized superblock.
    pub const CMD_RECONFIGURE: u32 = 7;
    /// Realize a fresh superblock, failing if one already exists.
    pub const CMD_CREATE_EXCL: u32 = 8;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mount_attr_layout_matches_linux() {
        assert_eq!(core::mem::size_of::<MountAttr>(), 32);
        assert_eq!(core::mem::offset_of!(MountAttr, attr_set), 0);
        assert_eq!(core::mem::offset_of!(MountAttr, attr_clr), 8);
        assert_eq!(core::mem::offset_of!(MountAttr, propagation), 16);
        assert_eq!(core::mem::offset_of!(MountAttr, userns_fd), 24);
    }

    #[test]
    fn open_and_mount_descriptor_flags_match_linux() {
        assert_eq!(FSOPEN_CLOEXEC, 1);
        assert_eq!(FSMOUNT_CLOEXEC, 1);
        assert_eq!(OPEN_TREE_CLONE, 1);
        assert_eq!(OPEN_TREE_CLOEXEC, 0o2000000);
        assert_eq!(AT_RECURSIVE, 0x8000);
        assert_eq!(AT_SYMLINK_NOFOLLOW, 0x100);
        assert_eq!(AT_EMPTY_PATH, 0x1000);
    }

    #[test]
    fn fsconfig_commands_match_linux() {
        assert_eq!(fsconfig::SET_FLAG, 0);
        assert_eq!(fsconfig::SET_STRING, 1);
        assert_eq!(fsconfig::SET_BINARY, 2);
        assert_eq!(fsconfig::SET_PATH, 3);
        assert_eq!(fsconfig::SET_PATH_EMPTY, 4);
        assert_eq!(fsconfig::SET_FD, 5);
        assert_eq!(fsconfig::CMD_CREATE, 6);
        assert_eq!(fsconfig::CMD_RECONFIGURE, 7);
        assert_eq!(fsconfig::CMD_CREATE_EXCL, 8);
    }

    #[test]
    fn move_mount_flags_match_linux() {
        assert_eq!(MOVE_MOUNT_F_SYMLINKS, 0x1);
        assert_eq!(MOVE_MOUNT_F_AUTOMOUNTS, 0x2);
        assert_eq!(MOVE_MOUNT_F_EMPTY_PATH, 0x4);
        assert_eq!(MOVE_MOUNT_T_SYMLINKS, 0x10);
        assert_eq!(MOVE_MOUNT_T_AUTOMOUNTS, 0x20);
        assert_eq!(MOVE_MOUNT_T_EMPTY_PATH, 0x40);
        assert_eq!(MOVE_MOUNT_SET_GROUP, 0x100);
        assert_eq!(MOVE_MOUNT_BENEATH, 0x200);
    }

    #[test]
    fn mount_attributes_match_linux() {
        assert_eq!(MOUNT_ATTR_RDONLY, 0x1);
        assert_eq!(MOUNT_ATTR_NOSUID, 0x2);
        assert_eq!(MOUNT_ATTR_NODEV, 0x4);
        assert_eq!(MOUNT_ATTR_NOEXEC, 0x8);
        assert_eq!(MOUNT_ATTR_ATIME, 0x70);
        assert_eq!(MOUNT_ATTR_RELATIME, 0);
        assert_eq!(MOUNT_ATTR_NOATIME, 0x10);
        assert_eq!(MOUNT_ATTR_STRICTATIME, 0x20);
        assert_eq!(MOUNT_ATTR_NODIRATIME, 0x80);
        assert_eq!(MOUNT_ATTR_IDMAP, 0x0010_0000);
        assert_eq!(MOUNT_ATTR_NOSYMFOLLOW, 0x0020_0000);
    }
}
