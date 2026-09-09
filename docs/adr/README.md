# Decisiones de arquitectura

Formato [MADR](https://adr.github.io/madr/). Un fichero por decisión:
`NNNN-titulo-en-kebab-case.md`. Los números no se reutilizan.

## Antes de decidir cualquier cosa

**Lee el índice de abajo.** Si tu decisión choca con un ADR `accepted`, no la
tomes: o sigues lo acordado, o propones un ADR nuevo que supersede al
anterior explicando qué ha cambiado. Reabrir una decisión ya cerrada sin
dejar constancia es la forma más rápida de que el proyecto se contradiga.

Estados: `proposed` · `accepted` · `rejected` · `deprecated` · `superseded by NNNN`

## Índice

| # | Decisión | Estado |
|---|---|---|
| [0001](0001-licencia-mit.md) | Licencia MIT para todo el proyecto | accepted |
| [0002](0002-tauri-rust.md) | Tauri + Rust como stack del cliente | accepted |
| [0003](0003-todo-en-contenedores.md) | Todo el desarrollo en contenedores | accepted |
| [0004](0004-primitivas-auditadas.md) | No escribir criptografía propia | accepted |
| [0005](0005-dos-mecanismos-activacion.md) | Dos mecanismos de activación de recuperación | accepted |
| [0006](0006-tareas-en-json-versionado.md) | Tareas como JSON versionado en el repo | accepted |
| [0007](0007-local-first-sin-servidor.md) | Núcleo local-first, sin operador de confianza | accepted |
| [0008](0008-relay-opcional-conocimiento-cero.md) | Compañero autoalojado opcional | **proposed** |
| [0009](0009-vsss-rs-para-reparto-de-umbral.md) | vsss-rs para el reparto de umbral | accepted |
| [0010](0010-english-as-project-language.md) | English as the project language | accepted |
| [0011](0011-code-as-documentation.md) | Code and tests are the documentation | accepted |
