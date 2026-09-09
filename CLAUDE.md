# Eternia

Herramienta de **recuperación social de umbral**: reparte un secreto entre
personas de confianza de forma que ninguna pueda leerlo sola y un grupo
suficiente pueda recuperarlo. Núcleo local-first que funciona sin red, **sin
ningún operador de confianza**. Opcionalmente, el usuario puede alojar su
propio compañero para automatizar avisos y distribución.

Candidatura a **#cryptograFREE** (RootedCON). Plan completo en
`~/.claude/plans/quiero-participar-en-este-parallel-sketch.md`.

**Fechas que mandan:** propuesta por email hasta el **28 dic 2026** · MVP
funcional el **10 feb 2027**.

## Lee esto antes de actuar

1. **`docs/adr/README.md`** — las decisiones ya tomadas. Si lo que vas a hacer
   choca con un ADR `accepted`, no lo hagas: propón un ADR que lo supersede y
   explica qué ha cambiado. Contradecir una decisión aceptada sin dejar
   constancia es cómo un proyecto se vuelve incoherente.
2. **`make board`** — qué hay en marcha y en qué estado.
3. **La tarea que vas a tocar** — `make show T=T-NNN`.

## Las cuatro reglas del concurso

Son eliminatorias. Toda decisión técnica se mide contra ellas:

1. **Open source permanente** — MIT, publicación irrevocable, espejo de
   RootedCON. Lo que se publique no se puede retirar.
2. **Multiplataforma** — Windows, macOS y Linux, con binarios verificables y
   build reproducible documentada.
3. **Para no técnicos** — instalación y uso sencillos, documentación de usuario.
4. **Legal siempre** — sin explotar vulnerabilidades ni sistemas de terceros.

Criterios de valoración, **en orden de peso publicado**: impacto en privacidad ›
**facilidad de uso** › calidad técnica › cobertura de categorías ›
documentación y verificabilidad. La usabilidad pesa más que la calidad técnica:
tenlo presente al decidir dónde invertir esfuerzo.

## Los tres agentes

El trabajo circula entre tres papeles que **no se solapan a propósito**:

| Agente | Hace | No hace |
|---|---|---|
| `planner` | Define tareas con DoD verificable, propone ADRs | Escribir código |
| `implementer` | Implementa la tarea, escribe tests | Decidir el trabajo, aprobarlo |
| `verifier` | Ejecuta cada DoD y aprueba o devuelve | Arreglar lo que verifica |

El `verifier` **no tiene herramientas de escritura**. Es deliberado: quien
verifica no puede arreglar, porque entonces deja de ser independiente.

Definiciones en `.claude/agents/`.

### El flujo

```
backlog ──ready──> ready ──start──> in-progress ──submit──> review ──pass──> done
                     ↑                                         │
                     └──────────────fail───────────────────────┘
                     
cualquier estado ──block──> blocked ──unblock──> ready
```

Cada transición se hace con `make`, que registra en el log de la tarea y mueve
el fichero con `git mv`. El historial del proyecto queda en git.

## Tareas

Un fichero JSON por tarea en `docs/tasks/<estado>/T-NNN.json`.
**El directorio es el estado.** Formato en `docs/tasks/SCHEMA.md`.

El **DoD es el contrato**: cada criterio lleva un comando exacto que lo
demuestra. Un DoD sin comandos verificables rompe el arnés, porque el verifier
no puede hacer su trabajo.

```sh
make board                      # panel
make show T=T-003               # detalle de una tarea
make verify T=T-003             # ejecuta su DoD
make validate-tasks             # comprueba el esquema
```

## Decisiones (ADR)

Formato [MADR](https://adr.github.io/madr/) en `docs/adr/`. Una decisión de
arquitectura no se toma dentro de una tarea: se escribe como ADR, se aprueba, y
luego se implementa.

```sh
make adr                        # lista con estados
make new-adr N=titulo-kebab     # crea desde plantilla
```

Las decisiones vigentes, en corto:

- **0001** MIT, y lo publicado es irreversible
- **0002** Tauri + Rust
- **0003** Todo en contenedores, nada instalado en la máquina
- **0004** **Nunca se implementa criptografía propia.** Se orquestan
  primitivas auditadas y se verifican contra vectores oficiales
- **0005** Dos mecanismos de activación (custodios como reloj + DMS mínimo),
  con quórum, retardo y veto compartidos
- **0006** Tareas como JSON versionado, no SQLite ni Linear
- **0007** Núcleo local-first sin operador de confianza; define qué queda
  fuera del concurso. **Las bases NO prohíben servidores** — «red» e
  «Internet» son categorías puntuables
- **0008** (`proposed`) Compañero **autoalojado por el usuario** (Docker de un
  comando): distribuye fragmentos, notifica la ventana de veto, DMS multicanal
  con credenciales del propio usuario, y recuerda verificar fragmentos.
  **Regla dura: el camino manual es de primera clase** — el compañero automatiza
  lo que ya se podía hacer a mano, no habilita nada nuevo. No se implementa
  mientras no pase a `accepted`

## Comandos

`make help` los lista todos. Los de uso diario:

```sh
make check          # formato + lint + tests — pasa esto antes de entregar
make test           # tests
make lint           # clippy con -D warnings
make rules          # comprueba las reglas del concurso verificables
```

**Todo pasa por `make`.** Si necesitas un comando que no existe, añádelo al
Makefile en vez de improvisarlo cada vez. Nada se ejecuta fuera del contenedor.

## GitHub

Toda gestión de GitHub va por `gh` (autenticado como `mangelsnc`).
`make pr N="título"` · `make pr-status` · `make ci`.

El repositorio **todavía no es público**: depende de cerrar T-005, la frontera
de qué se publica irrevocablemente. No lo publiques sin esa confirmación.

## Cómo se escribe aquí

- Código y comentarios en **castellano**, igual que el resto del repo.
- Los comentarios explican **por qué**, no qué. El qué se lee en el código.
- Los errores criptográficos son opacos a propósito: no distinguen entre
  contraseña incorrecta y datos manipulados.
- Tests contra **vectores oficiales**, no solo contra sí mismos. Un sistema
  puede ser perfectamente coherente consigo mismo y estar mal — ya pasó una
  vez en este repo.
- Sin auditoría externa, **no se reclaman garantías fuertes**. Se es explícito
  sobre lo que no se ha verificado.
- El núcleo (`crates/core`) **nunca** gana dependencias de red: la capacidad de
  red vive en un *crate* aparte, para que la separación sea estructural y no
  una promesa. `make check-no-network` lo comprueba.
