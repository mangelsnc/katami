#!/usr/bin/env python3
"""Gestión del panel de tareas.

El estado de una tarea es el directorio donde vive. Cambiar de estado es
mover el fichero con `git mv`, de modo que el historial quede en git.
"""
import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TASKS = ROOT / "docs" / "tasks"
STATES = ["backlog", "ready", "in-progress", "review", "done", "blocked"]
AGENTS = {"planner", "implementer", "verifier", "human"}


def now() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def find(task_id: str):
    """Devuelve (ruta, estado) de una tarea, o aborta si no existe o está duplicada."""
    hits = [(p, s) for s in STATES for p in TASKS.glob(f"{s}/{task_id}.json")]
    if not hits:
        die(f"no existe la tarea {task_id}")
    if len(hits) > 1:
        estados = ", ".join(s for _, s in hits)
        die(f"{task_id} aparece en varios estados ({estados}). Arréglalo a mano.")
    return hits[0]


def die(msg: str, code: int = 1):
    print(f"error: {msg}", file=sys.stderr)
    sys.exit(code)


def load(path: Path) -> dict:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as e:
        die(f"{path.relative_to(ROOT)} no es JSON válido: {e}")


def save(path: Path, task: dict):
    path.write_text(
        json.dumps(task, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )


def git(*args) -> subprocess.CompletedProcess:
    return subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, text=True)


# Comandos que ejecutan la batería completa: valen como puerta de calidad
# ("todo en verde") pero no demuestran un criterio concreto, porque no fallan
# de forma distinta según el criterio.
GENERIC_VERIFIES = {
    "make check",
    "make test",
    "make lint",
    "make fmt-check",
    "make board",
    "cargo test",
    "docker compose run --rm dev cargo test",
    "make validate-tasks",
    "python3 scripts/tasks.py validate",
    "make rules",
}

# Formas distintas de invocar lo mismo: se comparan tras normalizar, para que
# un criterio no se disfrace de otro cambiando la forma de escribirlo.
VERIFY_ALIASES = {
    "python3 scripts/tasks.py validate": "make validate-tasks",
    "docker compose run --rm dev cargo test": "make test",
    "docker compose run --rm dev cargo clippy --all-targets -- -D warnings": "make lint",
    "docker compose run --rm dev cargo fmt --check": "make fmt-check",
}


def canonical(verify: str) -> str:
    """Forma canónica de un comando, para detectar duplicados disfrazados."""
    v = " ".join(verify.split())
    return VERIFY_ALIASES.get(v, v)


def is_generic(verify: str) -> bool:
    """¿El comando ejecuta la batería completa en lugar de un test concreto?

    Un comando es genérico si no filtra por un test concreto: `cargo test`,
    `cargo test --test fichero` o `make check` ejecutan un conjunto y fallan
    igual sea cual sea el criterio que se quería demostrar.
    """
    v = " ".join(verify.split())
    if v in GENERIC_VERIFIES:
        return True
    if "cargo test" not in v:
        return False
    # Con `--exact` o `--` seguido de un nombre, el comando señala un test.
    if "--exact" in v:
        return False
    # `cargo test --test X` sin nada detrás ejecuta el fichero entero.
    parts = v.split()
    if "--test" in parts:
        i = parts.index("--test")
        # Genérico si tras el nombre del fichero no hay filtro de test.
        return len(parts) <= i + 2
    # `cargo test` pelado, o con opciones pero sin nombre de test.
    return v.endswith("cargo test")


def log_entry(task: dict, agent: str, action: str, note: str = ""):
    task.setdefault("log", []).append(
        {"ts": now(), "agent": agent, "action": action, "note": note}
    )


# ── comandos ────────────────────────────────────────────────────────────────


def cmd_board():
    """Panel de tareas por estado."""
    total = 0
    for state in STATES:
        files = sorted((TASKS / state).glob("*.json"))
        if not files:
            continue
        print(f"\n  {state.upper()}  ({len(files)})")
        for f in files:
            t = load(f)
            dod = t.get("dod", [])
            deps = t.get("depends_on") or []
            bits = [f"{len(dod)} criterios"]
            if deps:
                bits.append(f"tras {','.join(deps)}")
            if t.get("estimate_h"):
                bits.append(f"~{t['estimate_h']}h")
            print(f"    {t.get('id','?'):<7} {t.get('title','(sin título)')}")
            print(f"            {' · '.join(bits)}")
            total += 1
    if total == 0:
        print("\n  Panel vacío. Lanza el planner para crear tareas.\n")
    else:
        print(f"\n  {total} tareas\n")


def cmd_show(task_id: str):
    path, state = find(task_id)
    t = load(path)
    print(f"\n  {t['id']}  [{state}]  {t['title']}\n")
    if t.get("why"):
        print(f"  Por qué: {t['why']}\n")
    scope = t.get("scope", {})
    if scope.get("in"):
        print("  Entra:")
        for s in scope["in"]:
            print(f"    + {s}")
    if scope.get("out"):
        print("  NO entra:")
        for s in scope["out"]:
            print(f"    - {s}")
    print("\n  DoD:")
    for i, c in enumerate(t.get("dod", []), 1):
        print(f"    {i}. {c.get('check','?')}")
        print(f"       $ {c.get('verify','(sin comando)')}")
    if t.get("adr"):
        print(f"\n  ADRs: {', '.join(t['adr'])}")
    if t.get("depends_on"):
        print(f"  Depende de: {', '.join(t['depends_on'])}")
    print("\n  Log:")
    for e in t.get("log", []):
        note = f" — {e['note']}" if e.get("note") else ""
        print(f"    {e['ts']}  {e['agent']:<12} {e['action']}{note}")
    print()


def cmd_verify(task_id: str):
    """Ejecuta los verify del DoD. No cambia el estado: eso lo hace el verifier."""
    path, _ = find(task_id)
    t = load(path)
    dod = t.get("dod", [])
    if not dod:
        die(f"{task_id} no tiene DoD: no se puede verificar")

    failed, manual = [], []
    for i, c in enumerate(dod, 1):
        check = c.get("check", "?")
        verify = c.get("verify", "")
        print(f"\n─── {i}/{len(dod)}  {check}")
        if verify == "manual" or not verify:
            print("    MANUAL — requiere juicio humano")
            manual.append(check)
            continue
        print(f"    $ {verify}")
        r = subprocess.run(verify, shell=True, cwd=ROOT)
        if r.returncode == 0:
            print("    OK")
        else:
            print(f"    FALLA (código {r.returncode})")
            failed.append(check)

    print("\n" + "─" * 60)
    print(f"  {len(dod) - len(failed) - len(manual)} pasan · {len(failed)} fallan · {len(manual)} manuales")
    if failed:
        print("\n  Fallan:")
        for c in failed:
            print(f"    - {c}")
    if manual:
        print("\n  Pendientes de juicio humano:")
        for c in manual:
            print(f"    ? {c}")
    print()
    sys.exit(1 if failed else 0)


def move(task_id: str, target: str, agent: str, action: str, note: str = ""):
    path, state = find(task_id)
    if state == target:
        die(f"{task_id} ya está en {target}")
    t = load(path)
    log_entry(t, agent, action, note)
    save(path, t)

    dest = TASKS / target / path.name
    r = git("mv", str(path.relative_to(ROOT)), str(dest.relative_to(ROOT)))
    if r.returncode != 0:
        # Fichero aún no rastreado por git: mover en el filesystem.
        path.rename(dest)
    print(f"{task_id}: {state} -> {target}")
    if note:
        print(f"  {note}")


def cmd_next_task():
    """Siguiente id libre, considerando todos los estados."""
    ids = [
        int(p.stem.split("-")[1])
        for s in STATES
        for p in (TASKS / s).glob("T-*.json")
        if p.stem.split("-")[1].isdigit()
    ]
    print(f"T-{max(ids) + 1 if ids else 1:03d}")


def cmd_next_adr():
    adrs = [
        int(p.stem.split("-")[0])
        for p in (ROOT / "docs" / "adr").glob("[0-9]*.md")
        if p.stem.split("-")[0].isdigit()
    ]
    print(f"{max(adrs) + 1 if adrs else 1:04d}")


def cmd_validate():
    """Comprueba que las tareas cumplen el esquema.

    Distingue dos severidades:

    * **Problemas** (bloquean): defectos que están en nuestra mano corregir
      ahora, como una entrada nueva con fecha inventada o un DoD frágil en una
      tarea abierta.
    * **Avisos** (informan): defectos heredados que no se pueden corregir sin
      romper otra regla — un DoD ya verificado con evidencia, o un salto
      cronológico en un log que es append-only. Sirven para que el patrón no se
      repita, no para dejar el validador en rojo permanente.
    """
    problems = []
    warnings = []
    seen = {}

    for state in STATES:
        for path in sorted((TASKS / state).glob("*.json")):
            rel = path.relative_to(ROOT)
            t = load(path)

            for field in ("id", "title", "why", "scope", "dod", "log"):
                if not t.get(field):
                    problems.append(f"{rel}: falta '{field}'")

            tid = t.get("id")
            if tid and tid != path.stem:
                problems.append(f"{rel}: id '{tid}' no coincide con el fichero")
            if tid:
                if tid in seen:
                    problems.append(f"{rel}: id duplicado, ya está en {seen[tid]}")
                seen[tid] = state

            scope = t.get("scope") or {}
            if isinstance(scope, dict) and not scope.get("in"):
                problems.append(f"{rel}: scope.in vacío")

            dod = t.get("dod") or []
            for i, c in enumerate(dod, 1):
                if not c.get("check"):
                    problems.append(f"{rel}: criterio {i} sin 'check'")
                if not c.get("verify"):
                    problems.append(
                        f"{rel}: criterio {i} sin 'verify' (usa \"manual\" si es juicio humano)"
                    )

            # Dos criterios distintos con el mismo comando no se demuestran por
            # separado: si solo se cumpliera uno, ambos pasarían igual.
            by_cmd = {}
            for i, c in enumerate(dod, 1):
                raw = c.get("verify") or ""
                if not raw.strip() or raw.strip() == "manual":
                    continue
                by_cmd.setdefault(canonical(raw), []).append(i)
            for v, idxs in by_cmd.items():
                if len(idxs) < 2:
                    continue
                nums = ", ".join(str(i) for i in idxs)
                # Un comando repetido no demuestra dos criterios distintos, sea
                # genérico o no: si falla, no se sabe cuál de los dos falló.
                razon = (
                    "el comando genérico" if is_generic(v) else "exactamente el mismo comando"
                )
                msg = (
                    f"{rel}: los criterios {nums} comparten {razon} '{v}'. "
                    "Apunta cada uno a lo que lo demuestra para que fallen por separado"
                )
                (warnings if state == "done" else problems).append(msg)

            # El log es append-only, así que un desorden ya escrito NO se
            # arregla editando entradas: se informa, y se documenta con una
            # entrada nueva. Lo que sí es un error es añadir una entrada con
            # fecha anterior a la última, porque eso sí está en nuestra mano.
            log = t.get("log") or []
            stamps = [e.get("ts", "") for e in log]
            if stamps != sorted(stamps):
                culpables = [
                    i for i in range(1, len(stamps)) if stamps[i] < stamps[i - 1]
                ]
                ultimo = max(culpables) if culpables else 0
                # Si el salto está en la última entrada, alguien acaba de
                # añadirla con una fecha inventada: eso se corrige ahora.
                if ultimo == len(stamps) - 1:
                    problems.append(
                        f"{rel}: la última entrada del log tiene fecha anterior a la "
                        f"previa ({stamps[ultimo]} < {stamps[ultimo - 1]}). "
                        "Usa `make now`, no inventes la fecha"
                    )
                else:
                    warnings.append(
                        f"{rel}: el log tiene {len(culpables)} salto(s) cronológicos "
                        "heredados de fechas escritas a mano. No se editan (el log es "
                        "append-only): quedan documentados en el propio log"
                    )

            for e in t.get("log") or []:
                if e.get("agent") not in AGENTS:
                    problems.append(f"{rel}: agente desconocido '{e.get('agent')}'")

            for dep in t.get("depends_on") or []:
                if not any((TASKS / s / f"{dep}.json").exists() for s in STATES):
                    problems.append(f"{rel}: depende de {dep}, que no existe")

    # Una tarea en ready/in-progress con dependencias sin cerrar es un error de flujo.
    for state in ("ready", "in-progress"):
        for path in (TASKS / state).glob("*.json")            :
            t = load(path)
            for dep in t.get("depends_on") or []:
                if not (TASKS / "done" / f"{dep}.json").exists():
                    problems.append(
                        f"{path.relative_to(ROOT)}: está en {state} pero {dep} no está en done"
                    )

    if warnings:
        print(f"{len(warnings)} avisos (no bloquean):\n")
        for w in warnings:
            print(f"  {w}")
        print()

    if problems:
        print(f"{len(problems)} problemas:\n")
        for p in problems:
            print(f"  {p}")
        sys.exit(1)

    print(f"{len(seen)} tareas válidas")


USAGE = """uso: tasks.py <comando> [args]

  board                    panel por estado
  show T-NNN               detalle de una tarea
  verify T-NNN             ejecuta los verify del DoD
  validate                 comprueba el esquema
  next-task | next-adr     siguiente id libre

  ready T-NNN [nota]       backlog -> ready        (planner)
  start T-NNN              -> in-progress          (implementer)
  submit T-NNN [nota]      -> review               (implementer)
  pass T-NNN [nota]        -> done                 (verifier)
  fail T-NNN <motivo>      -> ready                (verifier)
  block T-NNN <motivo>     -> blocked
  unblock T-NNN [nota]     blocked -> ready        (planner)
"""

MOVES = {
    "ready":   ("ready",       "planner",     "note"),
    "start":   ("in-progress", "implementer", "started"),
    "submit":  ("review",      "implementer", "submitted"),
    "pass":    ("done",        "verifier",    "passed"),
    "fail":    ("ready",       "verifier",    "failed"),
    "block":   ("blocked",     "implementer", "blocked"),
    "unblock": ("ready",       "planner",     "unblocked"),
}


def main():
    if len(sys.argv) < 2:
        print(USAGE)
        sys.exit(2)
    cmd, args = sys.argv[1], sys.argv[2:]

    if cmd == "board":
        cmd_board()
    elif cmd == "validate":
        cmd_validate()
    elif cmd == "next-task":
        cmd_next_task()
    elif cmd == "next-adr":
        cmd_next_adr()
    elif cmd in ("show", "verify"):
        if not args:
            die(f"{cmd} necesita un id de tarea")
        (cmd_show if cmd == "show" else cmd_verify)(args[0])
    elif cmd in MOVES:
        if not args:
            die(f"{cmd} necesita un id de tarea")
        target, agent, action = MOVES[cmd]
        note = " ".join(args[1:])
        if cmd in ("fail", "block") and not note:
            die(f"{cmd} necesita un motivo: make {cmd} T-NNN \"por qué\"")
        move(args[0], target, agent, action, note)
    else:
        print(USAGE)
        sys.exit(2)


if __name__ == "__main__":
    main()
