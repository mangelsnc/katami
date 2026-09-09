---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# Tareas como JSON versionado en el repo

## Contexto y planteamiento del problema

Se monta un arnés de tres agentes (planner, implementer, verifier) que trabajan
de forma autónoma. Necesitan un almacén de tareas donde cada uno sepa el estado
de cada tarea y cuándo le toca actuar. Mangel dejó la elección abierta entre
Linear, SQLite o ficheros JSON.

## Condicionantes

* Requisito del usuario: el desarrollo debe quedar **documentado**
* Tres agentes deben leer y escribir el estado sin pisarse
* Los agentes trabajan con herramientas de fichero y shell, no con GUIs
* El proyecto es de un solo desarrollador

## Opciones consideradas

* Ficheros JSON en el repo, uno por tarea, con el directorio como estado
* SQLite
* Panel en Linear

## Resultado de la decisión

Opción elegida: **JSON en el repo, un fichero por tarea**, con el directorio
indicando el estado (`docs/tasks/<estado>/<id>.json`). Cambiar de estado es
`git mv`.

Razón principal: **el historial de tareas queda en git, junto al código que la
resuelve**. Una transición de estado aparece en un diff y en el log. Eso es
literalmente lo que se pidió al exigir que el desarrollo quede documentado.

### Consecuencias

* Bueno, porque el historial es gratis y auditable: `git log docs/tasks/`
  cuenta la historia del proyecto.
* Bueno, porque no hay dependencia de red ni de servicio externo, coherente
  con el espíritu local-first del producto (ADR 0007).
* Bueno, porque un agente puede leer el estado completo con `ls` y `cat`, sin
  cliente ni credenciales.
* Malo, porque no hay consultas ricas ni vistas agregadas. Se compensa con
  `make board`, que reconstruye el panel leyendo los ficheros.
* Malo, porque el estado en el nombre del directorio permite estados
  inconsistentes si alguien copia en vez de mover. Se detecta con
  `make validate-tasks`.

### Confirmación

`make board` muestra el panel. `make validate-tasks` comprueba que cada
fichero cumple `docs/tasks/SCHEMA.md` y que no hay ids duplicados en varios
estados.

## Pros y contras de las opciones

### SQLite

* Bueno, porque permite consultas ricas y garantiza integridad.
* Malo, porque **es un binario**: las transiciones de estado no se ven en un
  diff ni en una review. Rompe el requisito de documentar el desarrollo.

### Linear

* Bueno, porque la UI es excelente y Mangel ya tiene MCP conectado.
* Malo, porque saca la verdad del repo: el estado vive en un servicio ajeno,
  desacoplado del commit que resuelve la tarea.
* Malo, porque añade dependencia de red a un flujo que debe poder correr solo.

## Más información

Si en el futuro hace falta una vista más rica, se puede generar desde los JSON
sin cambiar el almacén.
