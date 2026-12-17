# kernel-abi — documentación técnica

**Versión:** 0.4 · **Fecha:** 2026-12-16 · **Estado:** contrato ABI inicial;
44 tests de host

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
   Linux x86_64 de 144 bytes; `Termios` es el de 60 bytes (`c_cc` en 17,
   `c_ispeed`/`c_ospeed` en 52/56), `WinSize` el de 8 bytes, `Statx` el de
   256 bytes (`stx_mnt_id` en 0x90, `__spare` en 0x98) y `CloneArgs` el
   `struct clone_args` de 88 bytes con las versiones de 64 (`SIZE_VER0`), 80
   (`SIZE_VER1`) y 88 (`SIZE_VER2`). `LinuxDirent` y `LinuxDirent64` describen
   las cabeceras de 18 y 19 bytes de `getdents` y `getdents64`.
   `OpenHow` (24 bytes: `flags`/`mode`/`resolve` en 0/8/16) modela `openat2` y
   `XattrArgs` (16 bytes: `value`/`size`/`flags` en 0/8/12) la familia
   `*xattrat`.
   `SockaddrNl` ocupa 12 bytes (familia 0, pad 2, pid 4, groups 8); en
   `socket.rs`, `Ucred` ocupa 12 bytes (`pid`/`uid`/`gid` en 0/4/8) y `CmsgHdr`
   16 bytes (`cmsg_len` en 0, `cmsg_level` en 8, `cmsg_type` en 12).
5. **API nueva de montaje** en el módulo `mount`: `FSOPEN_CLOEXEC` y
   `FSMOUNT_CLOEXEC` valen 1; `MOVE_MOUNT_F_EMPTY_PATH = 4` y
   `MOVE_MOUNT_T_EMPTY_PATH = 0x40`; `MOUNT_ATTR_RDONLY/NOSUID/NODEV/NOEXEC`
   valen 1/2/4/8 y los bits de atime son distintos de los `MS_*` clásicos.
   `fsconfig` sigue el enum Linux: `SET_FLAG=0`, `SET_STRING=1`,
   `SET_BINARY=2`, `SET_PATH=3`, `SET_PATH_EMPTY=4`, `SET_FD=5`,
   `CMD_CREATE=6`, `CMD_RECONFIGURE=7` y `CMD_CREATE_EXCL=8`.
4. **Números de syscall** en `syscall::nr`; el kernel devuelve `-ENOSYS` para
   los no listados. `IOPRIO_SET=251` e `IOPRIO_GET=252` acompañan al módulo
   `syscall::ioprio`, que codifica el word Linux `class << 13 | data`
   (`CLASS_NONE`/`RT`/`BE`/`IDLE`, `NR_LEVELS=8`, `DATA_MASK=0x1fff`) con
   `prio_value`/`prio_class`/`prio_data`; `nr` añade
   `NAME_TO_HANDLE_AT=303`, `OPEN_BY_HANDLE_AT=304`, `BPF=321`,
   `COPY_FILE_RANGE=326`, `SETXATTRAT=463`, `GETXATTRAT=464`,
   `LISTXATTRAT=465` y `REMOVEXATTRAT=466` (`MAX_NR=466`). `CloneFlags`
   corrige `NEWUTS=0x04000000`, `NEWIPC=0x08000000` y añade `NEWTIME=0x80`.
   `syscall::inotify` expone las
   máscaras y flags (`ONESHOT`, `EXCL_UNLINK`, `MASK_ADD`/`MASK_CREATE`,
   `ONLYDIR`, `DONT_FOLLOW`, `Q_OVERFLOW`, etc.).
6. **Sin `unsafe`**: este crate no toca memoria; solo describe el contrato.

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

- `cargo test -p kernel-abi --offline` en host: 44 tests.
- Tests de `size_of`, `align_of`, `offset_of`.
- Reparto actual: `caps` 3, `errno` 2, `types` 2, `flags` 4, `mount` 4,
  `signal` 2, `statfs` 2, `socket` 1, `structs` 18, `syscall` 2 (números
  comunes y encoding `ioprio`), `time` 1.
- En CI futuro: comparación con `statx`/`utsname` de Linux mediante un helper C
  o valores canónicos.

## 7. Próximos pasos

1. Añadir `Rusage`; `Statx` ya está completo a 256 bytes.
2. Añadir `SigAction`, `SigSet` e `Itimerval`; `Rlimit` ya existe.
3. Añadir flags `RESOLVE_*` de `openat2` (el struct `OpenHow` y los números
   ya están; el kernel hoy solo acepta `resolve == 0`), `seccomp` e `inotify`;
   las constantes de la API nueva de montaje ya están en `mount`, incluida la
   tabla canónica de comandos de `fsconfig`; revisar `EpollFlags`/`FutexFlags`
   al implementar cada syscall.
4. Generar un test de conformidad contra los headers de Linux.
5. Versionar el crate (`kernel_abi_version`) expuesto en `/proc/version`.
