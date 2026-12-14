# kernel-abi — documentación técnica

**Versión:** 0.2 · **Fecha:** 2026-12-13 · **Estado:** contrato ABI inicial;
34 tests de host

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
4. **Números de syscall** en `syscall::nr`; el kernel devuelve `-ENOSYS` para
   los no listados.
5. **Sin `unsafe`**: este crate no toca memoria; solo describe el contrato.

## 4. Interfaz pública

```rust
pub enum Errno { EPERM = 1, ENOENT = 2, /* ... */ }
pub type Result<T> = core::result::Result<T, Errno>;

pub struct OpenFlags(pub u32);
impl OpenFlags { pub const CREAT: Self; pub const CLOEXEC: Self; /* ... */ }

pub mod syscall { pub mod nr { pub const READ: u64 = 0; /* ... */ } }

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

- `cargo test -p kernel-abi --offline` en host: 34 tests.
- Tests de `size_of`, `align_of`, `offset_of`.
- Reparto actual: `caps` 3, `errno` 2, `types` 2, `flags` 4, `signal` 2,
  `statfs` 2, `structs` 17, `syscall` 1, `time` 1.
- En CI futuro: comparación con `statx`/`utsname` de Linux mediante un helper C
  o valores canónicos.

## 7. Próximos pasos

1. Añadir `Rusage`; `Statx` ya está completo a 256 bytes.
2. Añadir `SigAction`, `SigSet` e `Itimerval`; `Rlimit` ya existe.
3. Añadir flags de `openat2` (`RESOLVE_*`), `mount`, `seccomp` e `inotify`;
   revisar `EpollFlags`/`FutexFlags` al implementar cada syscall.
4. Generar un test de conformidad contra los headers de Linux.
5. Versionar el crate (`kernel_abi_version`) expuesto en `/proc/version`.
