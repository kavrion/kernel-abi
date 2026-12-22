//! Kernel identity strings shared by `uname(2)` and `/proc`.
//!
//! `SYSNAME` stays `Linux` because glibc, systemd and userland tools use it
//! to detect the Linux userspace ABI. Kavrion identity is carried by the
//! kernel release suffix (`-kavrion`) and by the version string.

/// `uname(2)` sysname required by the Linux userspace ABI.
pub const SYSNAME: &str = "Linux";
/// Public product name.
pub const PRODUCT: &str = "Kavrion";
/// Product version taken from the crate package version.
pub const PRODUCT_VERSION: &str = env!("CARGO_PKG_VERSION");
/// `uname(2)` release: product version with the Kavrion suffix.
pub const RELEASE: &str = concat!(env!("CARGO_PKG_VERSION"), "-kavrion");
/// `uname(2)` version string.
pub const VERSION: &str = concat!("#1 Kavrion ", env!("CARGO_PKG_VERSION"));
/// `uname(2)` machine architecture.
pub const MACHINE: &str = "x86_64";
/// `/proc/version` line.
pub const VERSION_LINE: &str = concat!(
    "Kavrion version ",
    env!("CARGO_PKG_VERSION"),
    "-kavrion (Kavrion) #1 Kavrion ",
    env!("CARGO_PKG_VERSION")
);
/// `/proc/sys/kernel/osrelease` value (without the trailing newline).
pub const OS_RELEASE: &str = RELEASE;
/// `/proc/sys/kernel/version` value (without the trailing newline).
pub const VERSION_SYSCTL: &str = VERSION;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_stays_linux_compatible_while_naming_kavrion() {
        assert_eq!(SYSNAME, "Linux");
        assert!(RELEASE.ends_with("-kavrion"));
        assert!(RELEASE.starts_with(PRODUCT_VERSION));
        assert!(VERSION.contains(PRODUCT));
        assert!(VERSION_LINE.starts_with("Kavrion version "));
        assert!(VERSION_LINE.contains(RELEASE));
        assert!(VERSION_LINE.contains(PRODUCT));
        assert_eq!(OS_RELEASE, RELEASE);
        assert_eq!(VERSION_SYSCTL, VERSION);
    }
}
