# kernel-abi — documentación técnica

## 1. Propósito

kernel-abi es el **contrato binario** entre el kernel y el userland. No contiene
lógica de kernel ni de userland: solo tipos, constantes y números. Cualquier
cambio incompatible aquí rompe binarios Arch.

## 2. Capa y dependencias

- Capa: ABI de userspace (nivel 0 del stack).
- Depende de: nada.
- Lo consumen: `kernel-core`, `kernel`, `kernel-fs`, `kernel-net`, `kernel-drivers`,
  `kernel-gfx`, `kernel-user`.
- `no_std`, `#![forbid(unsafe_code)]`.

## 3. Decisiones de diseño

1. **Newtypes** para PIDs, UIDs, off_t, etc., para que el compilador impida
   mezclar argumentos.
2. **Flags como structs** (`repr(transparent)`) con constantes asociadas, no
   enteros sueltos. Evita `O_RDONLY | PROT_WRITE` accidental.
3. **Structs `repr(C)`** y tests de tamaño/alineación. `Statx` es un prefijo
   documentado, no el struct completo todavía.
4. **Números de syscall** en `syscall::nr`; el kernel devuelve `-ENOSYS` para
   los no listados.
5. **Sin `unsafe`**: este crate no toca memoria; solo describe el contrato.

## 4. Interfaz pública

```rust
pub enum Errno { EPERM = 1, ENOENT = 2, /* ... */ }
pub type Result<T> = core::result::Result<T, Errno>;

pub struct OpenFlags(pub u32);
impl OpenFlags { pub const CREAT: Self; pub const CLOEXEC: Self; /* ... */ }

pub mod syscall::nr { pub const READ: u64 = 0; /* ... */ }

#[repr(C)] pub struct Timespec { pub tv_sec: i64, pub tv_nsec: i64 }
```

## 5. Niveles cubiertos

| Nivel | Syscalls | Estado |
|---|---|---|
| L0 | base busybox | números definidos |
| L1 | glibc/bash | números definidos |
| L2 | pacman/red | mayoría definidos |
| L3 | systemd | números clave definidos |
| L4 | DRM/input | ioctls aparte (kernel-gfx) |

## 6. Testing

- `cargo test -p kernel-abi` en host.
- Tests de `size_of`, `align_of`, `offset_of`.
- En CI futuro: comparación con `statx`/`utsname` de Linux mediante un helper C
  o valores canónicos.

## 7. Próximos pasos

1. Completar `Statx` al tamaño real de Linux y añadir `Stat`, `Rusage`.
2. Añadir `SigAction`, `SigSet`, `Itimerval`, `Rlimit` completos.
3. Añadir flags de `openat2` (`RESOLVE_*`), `mount`, `seccomp`, `epoll`.
4. Generar un test de conformidad contra los headers de Linux.
5. Versionar el crate (`kernel_abi_version`) expuesto en `/proc/version`.
