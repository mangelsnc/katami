# Formato de tarea

Una tarea es un fichero JSON en `docs/tasks/<estado>/<id>.json`.
**El directorio ES el estado.** Cambiar de estado = mover el fichero (`git mv`).

Estados: `backlog` → `ready` → `in-progress` → `review` → `done`, y `blocked`
como salida lateral desde cualquiera.

## Campos

| Campo | Oblig. | Qué es |
|---|---|---|
| `id` | sí | `T-NNN`, correlativo. Nunca se reutiliza |
| `title` | sí | Imperativo, una línea |
| `plan_step` | no | Paso del plan de `~/.claude/plans/` al que responde |
| `why` | sí | Por qué se hace. Sin esto no se puede juzgar si está bien resuelta |
| `scope` | sí | `in`: lista de lo que entra. `out`: lo que explícitamente NO entra |
| `dod` | sí | Definition of Done: lista de criterios **verificables por comando**. Ver abajo |
| `depends_on` | no | Ids que deben estar en `done` antes de empezar |
| `adr` | no | ADRs que condicionan esta tarea |
| `estimate_h` | no | Horas estimadas. El presupuesto real es ~8-12 h/semana |
| `notes` | no | Contexto libre del planner |
| `log` | sí | Bitácora append-only. Cada agente añade una entrada al actuar |

## El DoD es el contrato

Cada criterio del `dod` tiene:

- `check`: qué se comprueba, en una frase.
- `verify`: **comando exacto** que lo demuestra, o `"manual"` si es un juicio
  humano (usabilidad, redacción).

Un DoD con criterios no verificables es un DoD roto: el verifier no puede
hacer su trabajo y la tarea no se puede cerrar con evidencia. Si un criterio
no se puede comprobar por comando y no es genuinamente manual, hay que
reescribirlo.

## Entradas del log

```json
{ "ts": "2026-09-09T10:00:00Z", "agent": "planner", "action": "created", "note": "..." }
```

`agent`: `planner` | `implementer` | `verifier` | `human`.
`action`: `created` | `started` | `submitted` | `passed` | `failed` | `blocked` | `unblocked` | `note`.

Nunca se edita ni se borra una entrada. El log es el historial de por qué una
tarea está donde está.

## Ejemplo

```json
{
  "id": "T-004",
  "title": "Implementar reparto de umbral k-de-n",
  "plan_step": 4,
  "why": "Sin reparto no hay recuperación social: es el núcleo del producto.",
  "scope": {
    "in": ["Reparto k-de-n con librería auditada", "Metadatos por share"],
    "out": ["VSS (va en T-005)", "GUI"]
  },
  "dod": [
    {
      "check": "Cualquier combinación de k shares reconstruye el secreto",
      "verify": "docker compose run --rm dev cargo test --test threshold"
    },
    {
      "check": "k-1 shares no revelan nada",
      "verify": "docker compose run --rm dev cargo test --test threshold"
    },
    { "check": "Clippy limpio", "verify": "make lint" }
  ],
  "depends_on": ["T-003"],
  "adr": ["0004"],
  "estimate_h": 6,
  "log": [
    { "ts": "2026-09-09T10:00:00Z", "agent": "planner", "action": "created", "note": "Paso 4 del plan" }
  ]
}
```
