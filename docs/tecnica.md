# kernel-abi — documentación técnica

**Versión:** 0.5 · **Fecha:** 2026-12-20 · **Estado:** contrato ABI vigente;
47 tests de host

## 1. Propósito

kernel-abi es el **contrato binario** entre el kernel y el userland. No contiene
lógica de kernel ni de userland: solo tipos, constantes y números. Cualquier
cambio incompatible aquí rompe binarios Arch.

## 2. Capa y dependencias

- Capa: ABI de userspace (nivel 0 del stack).
- Depende de: nada.
- Lo consumen hoy: `kernel-core`, `kernel`, `kernel-fs`, `kernel-net`,
  `kernel-drivers` y `kernel-user`. `kernel-gfx` aún no lo declara en su
  `Cargo.toml`.
- `no_std`, `#![forbid(unsafe_code)]`.

## 3. Decisiones de diseño

1. **Newtypes** para PIDs, UIDs, off_t, etc., para que el compilador impida
   mezclar argumentos.
2. **Flags como structs** (`repr(transparent)`) con constantes asociadas, no
   enteros sueltos. Evita `O_RDONLY | PROT_WRITE` accidental.
3. **Structs `repr(C)`** y tests de tamaño/alineación. `Stat` es el layout
   Linux x86_64 de 144 bytes; `Termios` es el kernel ABI de 36 bytes (`c_cc`
   en 17; las velocidades viven en `termios2`, no modelado), `WinSize` el de
   8 bytes, `Statx` el de 256 bytes (`stx_mnt_id` en 0x90, `__spare` en 0x98)
   y `CloneArgs` el `struct clone_args` de 88 bytes con las versiones de 64
   (`SIZE_VER0`), 80 (`SIZE_VER1`) y 88 (`SIZE_VER2`). `LinuxDirent` y
   `LinuxDirent64` describen las cabeceras de 18 y 19 bytes de `getdents` y
   `getdents64`. `OpenHow` (24 bytes: `flags`/`mode`/`resolve` en 0/8/16) modela
   `openat2` y `XattrArgs` (16 bytes: `value`/`size`/`flags` en 0/8/12) la
   familia `*xattrat`. También están `Itimerspec` (32 bytes), `Itimerval`
   (32 bytes, dos `Timeval` en microsegundos para `getitimer`/`setitimer`),
   `SigEvent` (64 bytes: valor/signo/notify/tid y relleno),
   `SignalfdSiginfo` (128 bytes), `Fsid` (8 bytes) y `Statfs` (120 bytes), más
   `UtsName` (390 bytes) y `Rlimit`.
   `SockaddrNl` ocupa 12 bytes (familia 0, pad 2, pid 4, groups 8); en
   `socket.rs`, `Ucred` ocupa 12 bytes (`pid`/`uid`/`gid` en 0/4/8) y `CmsgHdr`
   16 bytes (`cmsg_len` en 0, `cmsg_level` en 8, `cmsg_type` en 12).
4. **API nueva de montaje** en el módulo `mount`: `FSOPEN_CLOEXEC` y
   `FSMOUNT_CLOEXEC` valen 1; `OPEN_TREE_CLONE = 1`, `OPEN_TREE_CLOEXEC =
   0o2000000`, `AT_RECURSIVE = 0x8000`, `AT_SYMLINK_NOFOLLOW = 0x100` y
   `AT_EMPTY_PATH = 0x1000`; `MOVE_MOUNT_F_EMPTY_PATH = 4`,
   `MOVE_MOUNT_T_EMPTY_PATH = 0x40`, `MOVE_MOUNT_SET_GROUP = 0x100` y
   `MOVE_MOUNT_BENEATH = 0x200`; `MOUNT_ATTR_RDONLY/NOSUID/NODEV/NOEXEC`
   valen 1/2/4/8 y los bits de atime son distintos de los `MS_*` clásicos.
   `MountAttr` replica `struct mount_attr` (32 bytes: `attr_set`/`attr_clr`/
   `propagation`/`userns_fd` en 0/8/16/24). `fsconfig` sigue el enum Linux:
   `SET_FLAG=0`, `SET_STRING=1`, `SET_BINARY=2`, `SET_PATH=3`,
   `SET_PATH_EMPTY=4`, `SET_FD=5`, `CMD_CREATE=6`, `CMD_RECONFIGURE=7` y
   `CMD_CREATE_EXCL=8`.
5. **Números de syscall** en `syscall::nr`; el kernel devuelve `-ENOSYS` para
   los no listados. `IOPRIO_SET=251` e `IOPRIO_GET=252` acompañan al módulo
   `syscall::ioprio`, que codifica el word Linux `class << 13 | data`
   (`CLASS_NONE`/`RT`/`BE`/`IDLE`, `NR_LEVELS=8`, `DATA_MASK=0x1fff`) con
   `prio_value`/`prio_class`/`prio_data`; `nr` incluye `GETRUSAGE=98`,
   `SETHOSTNAME=170`, `SETDOMAINNAME=171`, `NAME_TO_HANDLE_AT=303`,
   `OPEN_BY_HANDLE_AT=304`, `BPF=321`, `COPY_FILE_RANGE=326`, `IOPERM=173`,
   `TIMER_CREATE=222`..`TIMER_DELETE=226`, `GET_MEMPOLICY=239`, `OPEN_TREE=428`,
   `MOVE_MOUNT=429`, `FSOPEN=430`, `FSCONFIG=431`, `FSMOUNT=432`, `FSPICK=433`,
   `OPENAT2=437`, `MOUNT_SETATTR=442`, `QUOTACTL_FD=443`, `SETXATTRAT=463`, `GETXATTRAT=464`,
   `LISTXATTRAT=465` y `REMOVEXATTRAT=466` (`MAX_NR=466`). `CloneFlags`
   corrige `NEWUTS=0x04000000`, `NEWIPC=0x08000000` y añade `NEWTIME=0x80`.
   `syscall::inotify` expone las máscaras y flags (`ONESHOT`,
   `EXCL_UNLINK`, `MASK_ADD`/`MASK_CREATE`, `ONLYDIR`, `DONT_FOLLOW`,
   `Q_OVERFLOW`, etc.) y `syscall::waitid` los selectores, opciones y
   `CLD_*`.
6. **Sin `unsafe`**: este crate no toca memoria; solo describe el contrato.
7. **Módulos de contrato base**: `caps` fija `CAP_LAST_CAP=40`,
   `CAP_*` (0..=40), `LINUX_CAPABILITY_VERSION_1 = 0x1998_0330`,
   `LINUX_CAPABILITY_VERSION_2 = 0x2007_1026`,
   `LINUX_CAPABILITY_VERSION_3 = 0x2008_0522`,
   `capability_data_entries()` (1 entrada para v1, 2 para v2/v3),
   `CapUserHeader` (8 bytes) y `CapUserData` (12 bytes); `signal` incluye
   `SI_TIMER=-2` y el módulo `sigev` (`SIGNAL=0`, `NONE=1`, `THREAD=2`,
   `THREAD_ID=4`); `statfs` fija las
   magias (`TMPFS_MAGIC`, `PROC_SUPER_MAGIC`, `EXT4_SUPER_MAGIC`,
   `SYSFS_MAGIC`, `V9FS_MAGIC`, `PIPEFS_MAGIC`, `SOCKFS_MAGIC`,
   `ANON_INODE_FS_MAGIC`, ...) y el módulo `st` con los bits de `f_flags`;
   `seccomp` modela `seccomp(2)` con `AUDIT_ARCH_X86_64`, `SECCOMP_*`,
   `SockFilter` (8 bytes), `SockFprog` (16 bytes) y `SeccompData` (64 bytes).
8. **Cuotas (`quota.rs`)**: constantes Linux `USRQUOTA`/`GRPQUOTA`/`PRJQUOTA`,
   `MAXQUOTAS=3`, `SUBCMDMASK`/`SUBCMDSHIFT`, comandos `Q_SYNC`..`Q_GETNEXTQUOTA`,
   `qcmd(cmd, type)` y `Dqblk` (`repr(C)`, 72 bytes con `dqb_valid` en el
   offset 64). El kernel implementa `quotactl_fd` (443) con validación de fd y
   tipo y `-ENOSYS` para filesystems sin soporte de cuota.
9. **Identidad del kernel (`identity.rs`)**: `SYSNAME="Linux"` se mantiene para
   la ABI de glibc/systemd/userland; el producto se publica como `PRODUCT =
   "Kavrion"`, `PRODUCT_VERSION = "0.1.0"`, `RELEASE = "0.1.0-kavrion"`,
   `VERSION = "#1 Kavrion 0.1.0"`, `MACHINE = "x86_64"` y `VERSION_LINE =
   "Kavrion version 0.1.0-kavrion (Kavrion) #1 Kavrion 0.1.0"`. `OS_RELEASE`
   copia `RELEASE` y `VERSION_SYSCTL` copia `VERSION`. `uname(2)` y
   `/proc/sys/kernel/{ostype,osrelease,version}` consumen estas constantes;
   `KERNEL_NAME`/`KERNEL_RELEASE` en `kernel` las toman de aquí. La versión
   numérica `0.1.0` sigue disparando el Warning/taint old-kernel de systemd
   (< 5.14), que es benigno y no rompe el arranque.

## 4. Interfaz pública

```rust
pub enum Errno { EPERM = 1, ENOENT = 2, /* ... */ }
pub type Result<T> = core::result::Result<T, Errno>;

pub struct OpenFlags(pub u32);
impl OpenFlags { pub const CREAT: Self; pub const CLOEXEC: Self; /* ... */ }

pub mod syscall { pub mod nr { pub const READ: u64 = 0; /* ... */ } }

#[repr(C)] pub struct Ucred { pub pid: i32, pub uid: u32, pub gid: u32 }
#[repr(C)] pub struct CmsgHdr { pub cmsg_len: usize, pub cmsg_level: i32, pub cmsg_type: i32 }
#[repr(C)] pub struct Timespec { pub tv_sec: i64, pub tv_nsec: i64 }
#[repr(C)] pub struct Stat { pub st_dev: u64, /* ... */ pub __unused: [i64; 3] }
```

## 5. Niveles cubiertos

| Nivel | Syscalls | Estado |
|---|---|---|
| L0 | base busybox | números definidos |
| L1 | glibc/bash | números definidos |
| L2 | pacman/red | mayoría definidos |
| L3 | systemd | números clave definidos |
| L4 | DRM/input | ioctls aparte (futuro `kernel-gfx`) |

## 6. Testing

- `cargo test -p kernel-abi --offline` en host: 47 tests.
- Tests de `size_of`, `align_of`, `offset_of`.
- Reparto actual: `caps` 3, `errno` 2, `identity` 1, `types` 2, `flags` 4,
  `mount` 5, `seccomp` 2, `signal` 2, `statfs` 2, `socket` 1, `structs` 18,
  `syscall` 2 (números comunes y encoding `ioprio`), `time` 1.
- En CI futuro: comparación con `statx`/`utsname` de Linux mediante un helper C
  o valores canónicos.

## 7. Próximos pasos

1. Añadir `Rusage`; `Statx` ya está completo a 256 bytes.
2. Añadir `SigAction`, `SigSet` e `Itimerval`; `Rlimit` e `Itimerspec` ya
   existen.
3. Añadir flags `RESOLVE_*` de `openat2` en `flags.rs` (el número `OPENAT2`,
   `OpenHow` y los números de la API de montaje ya están; el kernel acepta la
   máscara `0x3f` y rechaza `BENEATH` e `IN_ROOT` simultáneos). Revisar
   `EpollFlags`/`FutexFlags` al implementar cada syscall; `seccomp`, `inotify`,
   `statfs` y `caps` ya tienen módulo.
4. Generar un test de conformidad contra los headers de Linux.
5. Versionar el crate (`kernel_abi_version`) expuesto en `/proc/version`.
6. Estado del workspace que condiciona el contrato: F6 integra red TCP fiable,
   DHCP con renovación/rebinding, ICMP `SOCK_DGRAM`/`SOCK_RAW` con
   `ping_group_range`, netlink `ROUTE`, arranque e instalación. La identidad
   Kavrion (`identity.rs`, con `SYSNAME=Linux`), el tiempo de arranque (~28 s
   de pared) y `xinstall` quedaron cerrados el 2026-12-17, y el flujo instalado
   se confirmó con la ISO online final del 2026-12-20. La ISO live aún usa el
   kernel de compatibilidad Arch; ISO9660/SquashFS/loop para la live Kavrion
   son el siguiente hito. Límites conocidos: DNS externo no verificable, errores
   ICMP completos pendientes, LUKS/btrfs fuera del MVP, Warning/taint old-kernel
   de systemd por versión numérica `0.1.0` y limitaciones de polkit/ACL de
   journal.
