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

### Cada criterio apunta a lo que lo demuestra

Dos criterios distintos **no pueden compartir el mismo comando**, sea genérico
o específico: si el comando falla, no se sabe cuál de los dos criterios falló. Si los
criterios 1, 2 y 3 ejecutan los tres `make check`, entonces basta con cumplir
uno para que los tres pasen: el DoD no distingue nada y la verificación se
vuelve decorativa.

Apunta cada criterio al test que lo prueba, de modo que **falle por separado**:

```
mal:   "verify": "docker compose run --rm dev cargo test --test threshold"   (×3)
bien:  "verify": "docker compose run --rm dev cargo test --test threshold cualquier_k_reconstruye -- --exact"
```

`make validate-tasks` rechaza los DoD que incumplen esto. En tareas ya
cerradas lo informa como **aviso**, no como error: una regla nueva no invalida
retroactivamente trabajo que se verificó con evidencia en su momento. El aviso
está para que el patrón no se repita.

Un comando de batería completa (`make check`, `make test`) sí vale como
criterio, pero **solo una vez** y con el sentido de «todo sigue en verde», no
como prueba de una propiedad concreta.

## Entradas del log

```json
{ "ts": "2026-09-09T10:00:00Z", "agent": "planner", "action": "created", "note": "..." }
```

`agent`: `planner` | `implementer` | `verifier` | `human`.
`action`: `created` | `started` | `submitted` | `passed` | `failed` | `blocked` | `unblocked` | `note`.

**Nunca se edita ni se borra una entrada**, tampoco su fecha. Si una entrada
antigua es incorrecta, se corrige **por adición**: una entrada nueva que diga
qué estaba mal. Un log append-only cuya regla se salta cuando estorba no es
append-only, y entonces no sirve de historial.

Consecuencia práctica: si el log tiene saltos cronológicos heredados,
`make validate-tasks` los informa como **aviso** y ahí se quedan. El orden real
de los hechos es el de aparición en la lista, no el de las fechas.

**Las fechas las genera el script, nunca se escriben a mano.** Una fecha
inventada parece plausible y acaba estando en el futuro respecto al reloj real,
con lo que el log deja de ser cronológico y el historial deja de ser
reconstruible. Al crear una tarea a mano, usa la salida de:

```sh
date -u +"%Y-%m-%dT%H:%M:%SZ"
```

`make validate-tasks` **bloquea** si la última entrada tiene fecha anterior a
la previa —eso acabas de escribirlo tú y se puede arreglar— y **avisa** de los
saltos heredados, que no se tocan.

Esta asimetría no es una rebaja de la exigencia: es la única forma de
sostener a la vez «el log va en orden» y «una entrada no se edita nunca». Un
salto ya escrito no se puede arreglar sin incumplir el append-only, así que se
informa y se documenta. Lo que sí se exige, y bloquea, es no volver a
introducirlo.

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
