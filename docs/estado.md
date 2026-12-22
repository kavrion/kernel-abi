# kernel-abi — estado y pendientes

## Estado

Contrato ABI de Linux x86_64 integrado en F6 (red, arranque e instalación).
`Stat` replica el `struct stat` de Linux
x86_64 (144 bytes), `Termios` el kernel ABI de 36 bytes (`c_cc` en el offset 17;
las velocidades viven en `termios2`, no modelado), `WinSize` ocupa 8 bytes y
`Statx` ya es el struct completo de 256 bytes: `stx_mnt_id` en 0x90 y
`__spare[13]` hasta 0x100. `StatxMask` define `STATX_BASIC_STATS = 0x7ff`.
`CloneArgs` replica el `struct clone_args` de Linux x86_64 (88 bytes) con
`SIZE_VER0`/`SIZE_VER1`/`SIZE_VER2` en 64/80/88 y los offsets de todos sus
campos fijados por tests. `LinuxDirent` (18 bytes de cabecera, `d_name` desde
18) y `LinuxDirent64` (19 bytes, `d_type` en 18) documentan los dos formatos de
`getdents`. `syscall::nr` cubre L0-L3; el resto se añade al implementar cada
nivel. Los `AT_*` de `types` siguen los valores Linux (`AT_FDCWD = -100`,
`AT_EMPTY_PATH = 0x1000`). `CloneFlags` fija `NEWUTS=0x04000000`,
`NEWIPC=0x08000000` y `NEWTIME=0x80` según Linux; `structs` incluye `OpenHow`
(24 bytes), `XattrArgs` (16 bytes), `Itimerspec` (32 bytes), `SignalfdSiginfo`
(128 bytes), `Fsid` (8 bytes) y `Statfs` (120 bytes). `syscall::nr` incluye
`GETRUSAGE=98`, `SETHOSTNAME=170`, `SETDOMAINNAME=171`, `NAME_TO_HANDLE_AT`,
`OPEN_BY_HANDLE_AT`, `BPF`, `COPY_FILE_RANGE`, `OPEN_TREE=428`,
`MOVE_MOUNT=429`, `FSOPEN=430`, `FSCONFIG=431`, `FSMOUNT=432`, `FSPICK=433`,
`OPENAT2=437`, `MOUNT_SETATTR=442`, `QUOTACTL_FD=443`, `SETXATTRAT=463` y los números 464-466
(`MAX_NR=466`). El módulo `identity` fija la identidad del kernel
(`SYSNAME="Linux"`, `PRODUCT="Kavrion"`, `PRODUCT_VERSION="0.1.0"`,
`RELEASE="0.1.0-kavrion"`, `VERSION="#1 Kavrion 0.1.0"`, `MACHINE="x86_64"`,
`VERSION_LINE="Kavrion version 0.1.0-kavrion (Kavrion) #1 Kavrion 0.1.0"`,
`OS_RELEASE=RELEASE` y `VERSION_SYSCTL=VERSION`). La suite de host suma 47
tests (incluye identidad, encoding `ioprio`, layouts de
`open_how`/`xattr_args`/`MountAttr` y los números nuevos). El módulo
`mount` añade las constantes Linux de la API nueva de montaje
(`open_tree`/`move_mount`/`fsopen`/`fsconfig`/`fsmount`/`mount_setattr`),
`OPEN_TREE_*`/`AT_*`, `MOUNT_ATTR_*` y `MountAttr` (32 bytes: `attr_set` 0,
`attr_clr` 8, `propagation` 16, `userns_fd` 24). El módulo `socket` define
`Ucred` (12 bytes: `pid` 0, `uid` 4, `gid` 8) y `CmsgHdr` (16 bytes:
`cmsg_len` 0, `cmsg_level` 8, `cmsg_type` 12) para
`SCM_CREDENTIALS`/`SCM_RIGHTS`; `SCM_RIGHTS` añade un array nativo de `int`;
`SockaddrNl` (12 bytes) queda en `structs`. Los módulos `caps` (`CAP_LAST_CAP=40`,
`CAP_*`, `LINUX_CAPABILITY_VERSION_3`, `CapUserHeader`, `CapUserData`),
`statfs` (magias y módulo `st`) y `seccomp` (`SECCOMP_*`, `SockFilter`,
`SockFprog`, `SeccompData`) forman parte del contrato. Faltan `Rusage`,
`SigAction`, `SigSet`, `Itimerval` y los flags `RESOLVE_*` de `openat2` (el
número `OPENAT2` y `OpenHow` ya están; el kernel acepta la máscara `0x3f`,
rechaza `BENEATH` e `IN_ROOT` simultáneos y aplica contención best-effort).

## Roadmap y pendientes

La fuente canónica de los próximos pasos es [`tecnica.md`](tecnica.md) §7. El
inventario de deuda y límites está en [`docs/README.md`](README.md) § Límites, deuda
y próximos pasos. Esta página no duplica esas listas.

Estado integrado del workspace:

1. F6 integra red (TCP fiable, DHCP con renovación/rebinding, sockets ICMP
   `SOCK_DGRAM`/`SOCK_RAW` y `ping_group_range` en
   `/proc/sys/net/ipv4/ping_group_range`, netlink `ROUTE`), arranque
   (systemd 262 hasta Multi-User) e instalación.
2. Identidad Kavrion sin romper la ABI Linux: cerrada el 2026-12-17 con
   `identity.rs` (`SYSNAME=Linux`, release `0.1.0-kavrion`). Verificado en VM:
   `uname -a` -> `Linux kavrion 0.1.0-kavrion #1 Kavrion 0.1.0 x86_64 GNU/Linux`,
   `hostnamectl` -> `Operating System: Kavrion`, `Kernel: Linux 0.1.0-kavrion`.
3. Tiempo de arranque: cerrado el 2026-12-17 con la caché de directorios de
   ext4; QEMU/OVMF/KVM baja de ~41 s a ~28 s de pared (kernel ~0.25 s,
   userspace dominante).
4. Instalación completa de `xinstall`: cerrada el 2026-12-17 con validación
   post-instalación y autoinstalación `cidata`, confirmada en la ISO online
   final del 2026-12-20. La ISO live aún usa el kernel de compatibilidad Arch
   enmascarado con `quiet`; Kavrion no tiene todavía ISO9660, SquashFS ni
   dispositivos loop, que son el siguiente hito para una live Kavrion completa.

Límites de alcance: el DNS externo no se puede verificar en el entorno; los
errores ICMP completos siguen pendientes; LUKS y el btrfs real quedan fuera del
MVP; systemd mantiene el Warning/taint old-kernel por la versión numérica
`0.1.0` (< 5.14); polkit y las ACL de journal tienen limitaciones conocidas.

- Próximos tipos y flags: [`tecnica.md`](tecnica.md) §7.
- Estado de fases del workspace y límites del contrato: [`docs/README.md`](README.md) § Límites, deuda y próximos pasos.
- Tests y verificación: [`uso.md`](uso.md).
