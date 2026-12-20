# kernel-abi — documentación

`docs/` es el portal de navegación de `kernel-abi`, el contrato binario entre el
kernel y el userland Linux x86_64. Un cambio incompatible aquí rompe los
binarios Arch compilados contra Linux. Esta carpeta no sustituye al código ni a
los tests: sirve para localizar rápido qué documento explica cada decisión, qué
archivo implementa cada pieza y qué test fija el comportamiento.

El crate es deliberadamente pequeño: tipos, constantes, flags, números de
syscall, señales y estructuras `repr(C)`. Si una duda es de propósito o de
reglas, la respuesta está en `contrato.md`; si es de diseño o de layout, en
`tecnica.md`; si es de organización o de dónde añadir código, en
`estructura.md`; si es de estado o de deuda, en `estado.md`; si es de
comportamiento verificable, en los tests dentro de `src/`.

## Cómo usar esta carpeta

| Necesitas | Empieza por | Después |
|---|---|---|
| Entender el contrato y sus reglas | `contrato.md` | `tecnica.md` §1-§3 |
| Saber qué está implementado y qué falta | `estado.md` | `tecnica.md` §7, `README.md` § Límites |
| Ver un layout, un offset o un número | `tecnica.md` §3-§5 | `../src/structs.rs`, `../src/socket.rs`, `../src/syscall.rs` |
| Añadir un tipo, flag, errno o syscall | `estructura.md` §4 | Tests del módulo afectado |
| Revisar compatibilidad con Linux | `tecnica.md` §3-§6 | `../src/*.rs` y la suite de host |
| Saber qué falta o qué es deuda | `tecnica.md` §7 | `estado.md` |

Regla de lectura: `docs/README.md` (este archivo) orienta; `contrato.md` resume
la frontera pública y sus reglas; `tecnica.md` define el contrato en detalle;
`estructura.md` explica el mapa físico. No dupliques aquí layouts completos ni el
árbol de archivos.

## Inventario de documentos

| Documento | Qué contiene | Cuándo usarlo | A quién sirve | Secciones clave |
|---|---|---|---|---|
| [`../README.md`](../README.md) | Índice del repositorio | Enlaces a las páginas de `docs/` | Primera lectura | Enlaces |
| [`contrato.md`](contrato.md) | Propósito, tabla de módulos, reglas y enlaces a los documentos canónicos. | Para entender qué cubre el contrato y qué no se puede cambiar. | Implementador, reviewer, integrador. | Propósito, Contenido, Reglas |
| [`estado.md`](estado.md) | Estado actual, layouts implementados y enlaces a roadmap y deuda. | Para saber qué está hecho y dónde están los pendientes. | Implementador y reviewer. | Estado, Roadmap y pendientes |
| [`uso.md`](uso.md) | Comando de build, verificación y dependencia del workspace. | Para compilar y ejecutar la suite de host. | Implementador e integrador. | Build, Verificación, Workspace |
| [`licencia.md`](licencia.md) | Licencia doble y referencias del repo. | Antes de redistribuir o citar el crate. | Integrador y release. | Licencia, Referencias |
| [`tecnica.md`](tecnica.md) | Decisiones de diseño, layouts canónicos, niveles L0-L4, reparto de tests y próximos pasos. | Para entender por qué un tipo es así o qué garantiza un layout. | Implementador y reviewer. | §3 Decisiones, §4 Interfaz, §5 Niveles, §6 Testing |
| [`estructura.md`](estructura.md) | Árbol de `src/`, responsabilidad por archivo, mapa de módulos, dónde añadir código y qué no debe entrar. | Antes de crear un tipo, mover un módulo o revisar límites de dependencia. | Implementador e integrador. | §2 Responsabilidad, §4 Dónde añadir, §6 Qué no entra, §7 Límites |

No hay carpeta `tests/`, `benches/` ni `examples/` en este repo. Los 47 tests
de host viven en `#[cfg(test)] mod tests` dentro de cada módulo de `src/`.

## Mapa orientado a tareas

| Pregunta real | Documento y sección | Código | Test |
|---|---|---|---|
| ¿Qué tamaño y offsets tiene `struct stat` o `struct clone_args`? | `tecnica.md` §3 y §4 | [`../src/structs.rs`](../src/structs.rs) (`Stat`) | `stat_layout` |
| ¿Cómo represento flags de `open` sin mezclar dominios? | `tecnica.md` §3 | [`../src/flags.rs`](../src/flags.rs) (`OpenFlags`) | `flags_union_and_contains` |
| ¿Qué valor de `errno` devuelvo y cómo lo convierto? | `tecnica.md` §3 | [`../src/errno.rs`](../src/errno.rs) (`Errno`) | `errno_values_match_linux`, `errno_roundtrip` |
| ¿Dónde añado una syscall nueva y actualizo `MAX_NR`? | `estructura.md` §4 "Nueva syscall" | [`../src/syscall.rs`](../src/syscall.rs) | `common_syscall_numbers` |
| ¿Qué números cubren L0-L3 y qué pasa con el resto? | `tecnica.md` §5 | [`../src/syscall.rs`](../src/syscall.rs) | `common_syscall_numbers` |
| ¿Qué formato tienen `getdents` y `getdents64`? | `tecnica.md` §3 | [`../src/structs.rs`](../src/structs.rs) (`LinuxDirent`, `LinuxDirent64`) | `dirent_layouts_use_the_linux_header_sizes` |
| ¿Cómo se modelan `termios` y `winsize` para la consola? | `tecnica.md` §3 | [`../src/structs.rs`](../src/structs.rs) (`Termios`, `WinSize`) | `termios_layout`, `winsize_layout` |
| ¿`Statx` está completo y qué bits lleva `stx_mask`? | `tecnica.md` §3-§4 | [`../src/structs.rs`](../src/structs.rs), [`../src/flags.rs`](../src/flags.rs) (`StatxMask`) | `statx_layout_is_256_bytes`, `statx_mask_covers_the_linux_basic_stats` |
| ¿Qué señales y flags de `sigaction` existen? | `tecnica.md` §4 | [`../src/signal.rs`](../src/signal.rs) | `common_signals` |
| ¿Cómo se evita mezclar `Pid`, `Uid` y `Off`? | `tecnica.md` §3 | [`../src/types.rs`](../src/types.rs) | `newtypes_are_transparent` |
| ¿Dónde están las constantes `AT_*` y `SEEK_*`? | `tecnica.md` §4 | [`../src/types.rs`](../src/types.rs) | `at_constants_match_linux` |
| ¿Qué layout tienen `ucred` y `cmsghdr` para `SCM_CREDENTIALS`? | `tecnica.md` §3 | [`../src/socket.rs`](../src/socket.rs) (`Ucred`, `CmsgHdr`) | `socket::tests::credential_control_layouts` |
| ¿Qué hago si cambio un struct existente? | `estructura.md` §6 y §7 | `../src/structs.rs` | Tests de `size_of`/`offset_of` del módulo |
| ¿Por qué el crate no puede tener dependencias? | `estructura.md` §7 | [`../Cargo.toml`](../Cargo.toml) | `cargo check` del crate |

## Mapa de módulos y entry points

| Módulo | Archivo(s) | Responsabilidad | API pública | Tests |
|---|---|---|---|---|
| Raíz | [`../src/lib.rs`](../src/lib.rs) | Declara módulos y reexporta los tipos base. | `Errno`, `Result`, `CloneArgs`, `Pid`, `Uid`, `Gid`, `Mode`, `Off`, `Ino`, `Size`, `SyscallResult` | 0 |
| `caps` | [`../src/caps.rs`](../src/caps.rs) | ABI de `capget`/`capset` y capability sets. | `CapUserHeader`, `CapUserData`, `CAP_*` | 3 |
| `errno` | [`../src/errno.rs`](../src/errno.rs) | Números de error Linux x86_64 y conversión. | `Errno` (`repr(i32)`), `Result<T>`, `as_i32`, `as_i64`, `from_i32` | 2 |
| `identity` | [`../src/identity.rs`](../src/identity.rs) | Identidad del kernel para `uname(2)` y `/proc`, manteniendo `SYSNAME=Linux` por compatibilidad de userspace. | `SYSNAME`, `PRODUCT`, `PRODUCT_VERSION`, `RELEASE`, `VERSION`, `MACHINE`, `VERSION_LINE`, `OS_RELEASE`, `VERSION_SYSCTL` | 1 |
| `types` | [`../src/types.rs`](../src/types.rs) | Newtypes escalares y constantes de argumentos. | `Pid`, `Uid`, `Gid`, `Mode`, `Dev`, `Ino`, `Off`, `Size`, `ClockId`; módulos `at`, `seek`, `wait`, `rename`; `STD*_FILENO` | 2 |
| `flags` | [`../src/flags.rs`](../src/flags.rs) | Flags como newtypes `repr(transparent)`. | `OpenFlags`, `AccessMode`, `MapFlags`, `ProtFlags`, `CloneFlags`, `StatxMask`, `EpollFlags`, `FutexFlags`; módulo `xattr` y `XATTR_*` | 4 |
| `mount` | [`../src/mount.rs`](../src/mount.rs) | Constantes y `struct mount_attr` de la API nueva de montaje. | `FSOPEN_CLOEXEC`, `FSMOUNT_CLOEXEC`, `OPEN_TREE_*`, `AT_RECURSIVE`/`AT_SYMLINK_NOFOLLOW`/`AT_EMPTY_PATH`, `MountAttr`, `MOVE_MOUNT_*`, `MOUNT_ATTR_*`, `fsconfig::*` | 5 |
| `quota` | [`../src/quota.rs`](../src/quota.rs) | ABI de cuotas Linux: comandos `quotactl_fd` y `struct dqblk`. | `USRQUOTA`/`GRPQUOTA`/`PRJQUOTA`, `qcmd`, `Q_*`, `Dqblk` (72 bytes) | 2 |
| `seccomp` | [`../src/seccomp.rs`](../src/seccomp.rs) | ABI de `seccomp(2)`: constantes, `sock_filter`/`sock_fprog` y `seccomp_data`. | `AUDIT_ARCH_X86_64`, `SECCOMP_*`, `SockFilter`, `SockFprog`, `SeccompData` | 2 |
| `signal` | [`../src/signal.rs`](../src/signal.rs) | Números de señal y flags de `sigaction`/`sigprocmask`/`signalfd`. | `Signal`, constantes `SIG*`, módulos `action`, `sig` y `sfd`, `SI_*` | 2 |
| `socket` | [`../src/socket.rs`](../src/socket.rs) | Estructuras de control de sockets (`SCM_CREDENTIALS` y `SCM_RIGHTS`). | `Ucred` (12 bytes), `CmsgHdr` (16 bytes) | 1 |
| `statfs` | [`../src/statfs.rs`](../src/statfs.rs) | Magias y flags de `statfs`. | constantes `*_MAGIC`, módulo `st` (`RDONLY`, `NOSUID`, `NODEV`, `NOEXEC`, `RELATIME`, `VALID`, ...) | 2 |
| `structs` | [`../src/structs.rs`](../src/structs.rs) | Estructuras `repr(C)` que cruzan la syscall. | `Timespec`, `Timeval`, `Stat`, `UtsName`, `OpenHow`, `XattrArgs`, `IoVec`, `WinSize`, `Termios`, `PollFd`, `Itimerspec`, `Itimerval`, `SigEvent`, `SignalfdSiginfo`, `Fsid`, `Statfs`, `SockaddrIn`, `SockaddrNl`, `SockaddrUn`, `Rlimit`, `StatxTimestamp`, `Statx`, `CloneArgs`, `LinuxDirent`, `LinuxDirent64`, `EpollEvent`; reexporta `Ucred`/`CmsgHdr` | 18 |
| `syscall` | [`../src/syscall.rs`](../src/syscall.rs) | Números de syscall x86_64, codificación de `ioprio` (`WHO_*`, `CLASS_*`, `prio_value`/`prio_class`/`prio_data`) y módulos `inotify`/`waitid`. | `MAX_NR`, módulo `nr` (incluye `GETRUSAGE=98`, `SETHOSTNAME=170`, `SETDOMAINNAME=171`, `OPENAT2=437`, `MOUNT_SETATTR=442`, `QUOTACTL_FD=443`, `SETXATTRAT` 463-466), módulos `ioprio`, `inotify` y `waitid` | 2 |
| `time` | [`../src/time.rs`](../src/time.rs) | Relojes y helpers de tiempo. | `CLOCK_*`, `NSEC_PER_SEC`, `USEC_PER_SEC`, `tfd::*`, `Timespec::{new, from_nanos, as_nanos}`, `Timeval::from_micros` | 1 |

Total: 47 tests de host. La tabla no repite el detalle de cada campo; para eso
está `tecnica.md` §3-§5 y el propio código. El módulo `ioprio` codifica el word
de 16 bits (`class << 13 | data`) con clases `NONE`/`RT`/`BE`/`IDLE` y niveles
`0..=7`; `inotify` expone las máscaras/flag Linux usadas por el kernel y
`waitid` los selectores, opciones y `si_code`.

## Superficie pública y contratos estables

- `Errno` es `repr(i32)` y sus valores deben coincidir con Linux x86_64. Los
  números existentes no se renumeran. `as_i64()` devuelve el valor negativo que
  viaja en `rax`; `from_i32()` solo reconoce el subconjunto usado hoy y devuelve
  `None` para el resto.
- Los newtypes de [`types.rs`](../src/types.rs) son `repr(transparent)` y
  existen para que el compilador impida mezclar identificadores, tamaños y
  offsets.
- Los flags de [`flags.rs`](../src/flags.rs) son newtypes con `bits`,
  `contains`, `union`, `intersection`, `BitOr` y `BitAnd`. Cada dominio tiene su
  tipo: no se debe pasar `ProtFlags` donde se espera `MapFlags`.
- Las estructuras de [`structs.rs`](../src/structs.rs) son `repr(C)` y sus
  tamaños/offsets están fijados por tests. `EpollEvent` es `repr(C, packed)`.
  Los arrays flexibles (`LinuxDirent`, `LinuxDirent64`) solo cubren la cabecera;
  el nombre queda fuera del `size_of`.
- `syscall::nr` solo contiene los números necesarios para los niveles de
  compatibilidad actuales. `MAX_NR` es el límite declarado y el kernel devuelve
  `-ENOSYS` para lo no listado.
- El crate es `no_std` fuera de tests, `#![forbid(unsafe_code)]` y no tiene
  dependencias. Un cambio incompatible se hace con un tipo o número nuevo, no
  reutilizando uno existente.

Ejemplo de uso del contrato desde un consumidor:

```rust
use kernel_abi::Errno;
use kernel_abi::flags::{MapFlags, OpenFlags};
use kernel_abi::structs::Stat;

let flags = OpenFlags::CREAT | OpenFlags::WRONLY;
assert!(flags.contains(OpenFlags::CREAT));
assert_eq!(flags.bits(), 0o1 | 0o100);

assert_eq!(Errno::ENOENT.as_i64(), -2);
assert_eq!(core::mem::size_of::<Stat>(), 144);
assert_eq!(MapFlags::PRIVATE.bits(), 0x02);
```

El ejemplo verifica el estilo esperado: flags componibles, errores explícitos y
layouts comprobables sin `unsafe`.

## Tests y verificación

| Tipo | Qué cubre | Comando |
|---|---|---|
| Host (47) | Valores de `errno`, transparencia de newtypes, identidad del kernel, unión de flags, señales, tamaños/alineaciones/offsets, números de syscall, codificación `ioprio`, constantes y layouts de `seccomp`, capabilities y helpers de tiempo. | `cargo test -p kernel-abi --offline` |
| Compilación bare-metal | Que el crate compila para el target del kernel sin `std`. | `cargo check -p kernel-abi --target x86_64-unknown-none --offline` |
| Lint | Ausencia de avisos en el crate y sus tests. | `cargo clippy -p kernel-abi --all-targets --offline -- -D warnings` |
| Integración externa | Comportamiento observable de syscalls y layouts a través del kernel y userland. | Smokes de `kernel-tests` |

Comandos de integración, desde la raíz del workspace y con la imagen generada
antes con `cargo xtask image`:

```bash
./repos/kernel-tests/qemu/boot-smoke.sh esp
TIMEOUT=90 ./repos/kernel-tests/qemu/matrix-smoke.sh
python3 repos/kernel-tests/qemu/interactive-smoke.py esp
python3 repos/kernel-tests/qemu/ash-smoke.py esp
python3 repos/kernel-tests/qemu/bash-smoke.py esp
```

No hay un binario bare-metal propio en este crate: los smokes ejercitan la ABI
a través de `kernel-core` y `kernel`. Si un cambio de layout rompe el userland,
el síntoma aparece primero en esos smokes, no en los tests de host.

## Límites, deuda y próximos pasos

- El contrato es inicial y cubre lo que usan L0-L3. Faltan `Rusage`, `SigAction`,
  `SigSet`, `Itimerval`, los flags `RESOLVE_*` de `openat2` (el número `OPENAT2`
  y `OpenHow` ya están; el kernel acepta máscara `0x3f` y rechaza `BENEATH` e
  `IN_ROOT` simultáneos) y la revisión de `EpollFlags`/`FutexFlags` al
  implementar cada syscall. `seccomp` ya tiene módulo propio, la API nueva de
  montaje expone sus constantes y `MountAttr`, y `syscall::ioprio`/`inotify`/
  `waitid` cubren encoding, máscaras y selectores.
- `from_i32()` no es exhaustivo: si se añade un `Errno` que deba reconstruirse
  desde un entero, hay que ampliar la conversión y su test.
- La conformidad automática contra headers de Linux sigue pendiente; hoy se usan
  valores y offsets canónicos en los tests de host.
- No se versiona el crate ni se expone `kernel_abi_version` en `/proc/version`;
  la identidad visible sale de `identity.rs` (`RELEASE` `0.1.0-kavrion`,
  `VERSION_LINE` `Kavrion version 0.1.0-kavrion (Kavrion) #1 Kavrion 0.1.0`).
- Estado del workspace: F6 integra red TCP fiable, DHCP con renovación y
  rebinding, ICMP `SOCK_DGRAM`/`SOCK_RAW` con
  `/proc/sys/net/ipv4/ping_group_range`, netlink `ROUTE`, arranque de systemd
  262 hasta Multi-User e instalación. La identidad Kavrion, el arranque de
  ~28 s y `xinstall` quedaron cerrados el 2026-12-17; el flujo instalado se
  confirmó con la ISO online final del 2026-12-20. La ISO live aún usa el
  kernel de compatibilidad Arch enmascarado con `quiet`; Kavrion no tiene
  todavía ISO9660, SquashFS ni dispositivos loop, que son el siguiente hito
  para una live Kavrion completa. La ABI debe acompañar los syscalls nuevos sin
  cambiar layouts existentes.
- Límites del MVP y pendientes del workspace: el DNS externo no se puede
  verificar en el entorno; faltan los errores ICMP completos; LUKS y el btrfs
  real quedan fuera del MVP; systemd mantiene el Warning/taint old-kernel por
  la versión numérica `0.1.0` (< 5.14) aunque la identidad ya sea Kavrion;
  polkit y las ACL de journal tienen limitaciones conocidas. Siguen abiertos
  hardware físico, scheduler SMP por CPU, aislamiento DMA estricto y CI
  local/remota.
- Cualquier struct nuevo que cruce la syscall necesita test de tamaño, alineación
  y offsets; no se acepta un layout “razonable” sin comprobación.

## Documentos relacionados y reglas de dependencia

Dentro del workspace, por nombre:

- `kernel-core/docs/README.md`: consumidor principal de `Errno`, flags y
  estructuras.
- `kernel-fs/docs/README.md`, `kernel-net/docs/README.md` y
  `kernel-drivers/docs/README.md`: consumidores de tipos ABI en sus capas.
- `kernel-tests/qemu/README.md`: smokes que validan el contrato desde el
  userland.
- [`docs/estado-y-roadmap.md`](../../../docs/estado-y-roadmap.md),
  [`docs/estructura.md`](../../../docs/estructura.md) y
  [`docs/build-y-pruebas.md`](../../../docs/build-y-pruebas.md): estado del
  workspace, organización y validación.
- [`kernel/docs/tecnica/03-memoria-y-page-cache.md`](../../kernel/docs/tecnica/03-memoria-y-page-cache.md)
  y [`kernel/docs/tecnica/08-proximos-pasos.md`](../../kernel/docs/tecnica/08-proximos-pasos.md):
  contexto de los subsistemas que más presión ponen sobre `mmap`, `statx`,
  `termios` y `futex`.

Reglas de dependencia:

```text
kernel-abi -> (nada)
kernel-core, kernel, kernel-fs, kernel-net, kernel-drivers, kernel-user
    -> kernel-abi
```

`kernel-gfx` todavía no declara `kernel-abi` en su `Cargo.toml`. No debe haber
dependencias circulares ni crates externos dentro de `kernel-abi`.

## Cómo mantener este índice

1. Si añades, renombras o eliminas un documento en `docs/`, actualiza el
   inventario y el mapa de tareas en el mismo cambio. El README del repo es el
   índice y debe enlazar la página nueva.
2. Si añades un módulo, un tipo público o un test relevante, actualiza la tabla
   de módulos (`contrato.md` y este documento) y el total de tests (`estado.md`).
3. Si cambias un contrato estable, actualiza `tecnica.md` §3-§5, el test de
   layout y la sección de límites.
4. Si cambia el estado de fases, actualiza `estado.md` y “Límites, deuda y
   próximos pasos” sin prometer funcionalidad que el código no tenga.
5. Verifica que todos los enlaces relativos (`../src/...`, `../README.md`,
   `contrato.md`, `estado.md`, `uso.md`, `licencia.md`, `tecnica.md`,
   `estructura.md`) resuelven. No uses rutas absolutas locales ni enlaces a
   documentos internos que no estén publicados en el repo.
