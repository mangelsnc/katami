# Panel de tareas

Una tarea es un JSON. **El directorio donde vive es su estado.** Cambiar de
estado es mover el fichero, y eso se hace con `make`, nunca a mano: los
objetivos de `make` registran la transición en el log de la tarea y mueven con
`git mv`, de modo que el historial queda en git.

Formato: [`SCHEMA.md`](SCHEMA.md) · Por qué JSON y no SQLite ni Linear:
[ADR 0006](../adr/0006-tareas-en-json-versionado.md)

## Estados

| Estado | Significa | Quién saca de aquí |
|---|---|---|
| `backlog` | Definida, aún no ejecutable | planner (`make ready`) |
| `ready` | Dependencias cerradas, se puede empezar | implementer (`make start`) |
| `in-progress` | Alguien la está haciendo | implementer (`make submit` / `make block`) |
| `review` | Entregada, pendiente de verificar | verifier (`make pass` / `make fail`) |
| `done` | DoD cumplido con evidencia | — |
| `blocked` | Falta una decisión o hay un conflicto | planner (`make unblock`) |

## Quién actúa cuándo

Un agente sabe que le toca mirando el panel:

* Hay algo en `ready` → le toca al **implementer**
* Hay algo en `review` → le toca al **verifier**
* `ready` está vacío, o hay algo en `blocked` que ya se puede desbloquear →
  le toca al **planner**
* Hay algo en `blocked` que espera una decisión de Mangel → le toca a la
  **persona**, y conviene decírselo

```sh
make board
```

## Reglas que no se rompen

* **El log es append-only.** Nunca se edita ni se borra una entrada: es el
  historial de por qué una tarea está donde está.
* **El DoD no lo cambia quien implementa.** Si está mal, se bloquea la tarea y
  se dice por qué. Ajustar el DoD para que encaje con lo construido vacía de
  sentido la verificación.

  Ya pasó una vez, en T-008: se reescribió un criterio que bloqueaba («los
  logs están en orden») por uno que el estado incumplido satisfacía. El
  verifier lo detectó comparando con el DoD original del planner. Si un
  criterio resulta imposible de cumplir, la salida es **decir por qué y
  reformularlo para que siga exigiendo algo**, no bajar el listón hasta la
  realidad.

* **Un criterio debe morir si se rompe lo que verifica.** La prueba es mutilar
  el código y comprobar que el criterio falla. Un criterio que pasa con la
  funcionalidad desactivada es decorativo.
* **Nadie aprueba su propio trabajo.** El verifier no tiene herramientas de
  escritura precisamente para que no pueda arreglar lo que juzga.
* **Los ids no se reutilizan.** Ni los de tarea ni los de ADR.
* **Las fechas del log las genera el script.** `make now` si necesitas una a
  mano. Una hora inventada acaba estando en el futuro y rompe el orden del
  historial.
* **Cada criterio del DoD apunta al test que lo demuestra**, para que falle por
  separado. Ver [`SCHEMA.md`](SCHEMA.md).
