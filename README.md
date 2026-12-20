# kernel-abi

Contrato de ABI de userspace de Linux para kernel. Es la frontera pública: si esto
cambia mal, los binarios Arch dejan de funcionar.

Contrato ABI vigente consumido por el kernel Kavrion y el userland Linux;
47 tests de host. Incluye el módulo `identity` (`SYSNAME=Linux`,
`PRODUCT=Kavrion`, release `0.1.0-kavrion`) compartido por `uname(2)` y
`/proc`.

| Documento | Contenido |
|---|---|
| [docs/contrato.md](docs/contrato.md) | Propósito, tabla de módulos y reglas del contrato. |
| [docs/estado.md](docs/estado.md) | Estado actual y enlaces a roadmap, deuda y pendientes. |
| [docs/uso.md](docs/uso.md) | Build, verificación y dependencia del workspace. |
| [docs/licencia.md](docs/licencia.md) | Licencia doble y referencias. |
| [docs/tecnica.md](docs/tecnica.md) | Decisiones de diseño, layouts y niveles L0-L4. |
| [docs/estructura.md](docs/estructura.md) | Árbol de `src/`, dónde añadir código y límites. |

Índice completo: [docs/README.md](docs/README.md).

Licencia: GPL-3.0-or-later o comercial Kavrion - X - Xscriptor; ver [LICENSE](LICENSE), [LICENSE-GPL-3.0](LICENSE-GPL-3.0) y [COMMERCIAL.md](COMMERCIAL.md).
