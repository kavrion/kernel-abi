//! Filesystem magic numbers and `statfs` flags (Linux x86_64).
//!
//! The kernel reports these identifiers in `struct statfs` so tools such as
//! `df`, `stat -f` and `systemd` can classify a mount without probing it.

/// `tmpfs` magic, also used by `devtmpfs` and an unnamed rootfs.
pub const TMPFS_MAGIC: i64 = 0x0102_1994;
/// `procfs` magic.
pub const PROC_SUPER_MAGIC: i64 = 0x0000_9fa0;
/// `ext2`/`ext3`/`ext4` superblock magic.
pub const EXT4_SUPER_MAGIC: i64 = 0x0000_ef53;
/// Overlay filesystem magic.
pub const OVERLAYFS_SUPER_MAGIC: i64 = 0x794c_7630;
/// `ramfs` magic, reported for the legacy `rootfs` and initramfs mounts.
pub const RAMFS_MAGIC: i64 = 0x8584_58f6;
/// `sysfs` magic.
pub const SYSFS_MAGIC: i64 = 0x6265_6572;
/// 9P filesystem magic.
pub const V9FS_MAGIC: i64 = 0x0102_1997;
/// Anonymous pipe filesystem magic.
pub const PIPEFS_MAGIC: i64 = 0x5049_5045;
/// Socket filesystem magic.
pub const SOCKFS_MAGIC: i64 = 0x534f_434b;
/// Anonymous inode filesystem magic (eventfd, epoll, signalfd, timerfd).
pub const ANON_INODE_FS_MAGIC: i64 = 0x0904_1934;
/// Pseudoterminal slave filesystem magic.
pub const DEVPTS_SUPER_MAGIC: i64 = 0x0000_1cd1;

/// `statfs` `f_flags` bits.
pub mod st {
    /// Read-only filesystem.
    pub const RDONLY: i64 = 0x0001;
    /// No set-user-ID or set-group-ID bits.
    pub const NOSUID: i64 = 0x0002;
    /// No device nodes.
    pub const NODEV: i64 = 0x0004;
    /// No executable mappings.
    pub const NOEXEC: i64 = 0x0008;
    /// Writes are synchronous.
    pub const SYNCHRONOUS: i64 = 0x0010;
    /// Mandatory locking.
    pub const MANDLOCK: i64 = 0x0040;
    /// Writes always append.
    pub const WRITE: i64 = 0x0080;
    /// File data is immutable.
    pub const IMMUTABLE: i64 = 0x0200;
    /// Access times are not updated.
    pub const NOATIME: i64 = 0x0400;
    /// Directory access times are not updated.
    pub const NODIRATIME: i64 = 0x0800;
    /// Relative access-time updates.
    pub const RELATIME: i64 = 0x1000;
    /// The remaining flags are valid.
    pub const VALID: i64 = 0x8000;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic_values_match_linux() {
        assert_eq!(TMPFS_MAGIC, 0x0102_1994);
        assert_eq!(PROC_SUPER_MAGIC, 0x9fa0);
        assert_eq!(EXT4_SUPER_MAGIC, 0xef53);
        assert_eq!(ANON_INODE_FS_MAGIC, 0x0904_1934);
    }

    #[test]
    fn flags_are_distinct_bits() {
        let flags = [
            st::RDONLY,
            st::NOSUID,
            st::NODEV,
            st::NOEXEC,
            st::SYNCHRONOUS,
            st::MANDLOCK,
            st::WRITE,
            st::IMMUTABLE,
            st::NOATIME,
            st::NODIRATIME,
            st::RELATIME,
            st::VALID,
        ];
        let mut seen = 0i64;
        for flag in flags {
            assert_eq!(seen & flag, 0);
            seen |= flag;
        }
    }
}
