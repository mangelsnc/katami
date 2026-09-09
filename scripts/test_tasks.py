#!/usr/bin/env python3
"""Tests del arnés de tareas.

El validador es lo que sostiene la disciplina del DoD, así que necesita sus
propios tests: si deja de detectar un defecto, nadie se enteraría hasta que
un DoD frágil pasara la revisión.

Ejecutar: python3 scripts/test_tasks.py
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import tasks  # noqa: E402

fallos = []


def check(nombre: str, condicion: bool, detalle: str = ""):
    if condicion:
        print(f"  OK   {nombre}")
    else:
        print(f"  FALLA {nombre}  {detalle}")
        fallos.append(nombre)


# ── Detección de comandos genéricos ─────────────────────────────────────────

def test_detecta_comandos_genericos():
    """Un comando que ejecuta un conjunto no demuestra un criterio concreto."""
    for cmd in [
        "make check",
        "make test",
        "cargo test",
        "docker compose run --rm dev cargo test",
        "docker compose run --rm dev cargo test --test threshold",
        "make validate-tasks",
    ]:
        check(f"genérico: '{cmd}'", tasks.is_generic(cmd))


def test_acepta_comandos_que_senalan_un_test():
    """Con --exact el comando apunta a un test y falla por separado."""
    for cmd in [
        "docker compose run --rm dev cargo test --test threshold foo -- --exact",
        "docker compose run --rm dev cargo test --test vss bar -- --exact",
        "grep -q 'algo' fichero.md",
        "make check-no-network",
    ]:
        check(f"específico: '{cmd[:50]}'", not tasks.is_generic(cmd))


def test_alias_reconoce_el_mismo_comando_disfrazado():
    """Dos formas de invocar lo mismo deben colapsar a la misma canónica."""
    check(
        "alias validate",
        tasks.canonical("python3 scripts/tasks.py validate")
        == tasks.canonical("make validate-tasks"),
    )
    check(
        "alias cargo test",
        tasks.canonical("docker compose run --rm dev cargo test")
        == tasks.canonical("make test"),
    )
    check(
        "comandos distintos no colapsan",
        tasks.canonical("make lint") != tasks.canonical("make test"),
    )


def test_normaliza_espacios():
    check(
        "espacios irrelevantes",
        tasks.canonical("make   check") == tasks.canonical("make check"),
    )


def test_duplicado_exacto_se_detecta_aunque_no_sea_generico():
    """Dos criterios con el mismo comando no se demuestran por separado.

    Da igual que el comando sea específico: si falla, no se sabe cuál de los
    dos criterios falló. El verifier de T-008 detectó que estos casos escapaban.
    """
    import json
    import subprocess
    import os

    tmp = "docs/tasks/backlog/T-998.json"
    casos = [
        (["make check-no-network"] * 2, True, "no genérico duplicado"),
        (["make verify T=T-003"] * 2, True, "make verify duplicado"),
        (
            ["docker compose run --rm dev cargo test --test t a -- --exact"] * 2,
            True,
            "--exact duplicado literalmente",
        ),
        (
            [
                "docker compose run --rm dev cargo test --test t a -- --exact",
                "docker compose run --rm dev cargo test --test t b -- --exact",
            ],
            False,
            "--exact con tests distintos",
        ),
    ]
    for cmds, debe_fallar, nombre in casos:
        tarea = {
            "id": "T-998",
            "title": nombre,
            "why": "prueba",
            "scope": {"in": ["prueba"], "out": []},
            "dod": [{"check": chr(97 + i), "verify": c} for i, c in enumerate(cmds)],
            "log": [
                {
                    "ts": "2026-09-09T12:00:00Z",
                    "agent": "planner",
                    "action": "created",
                    "note": "prueba",
                }
            ],
        }
        with open(tmp, "w", encoding="utf-8") as fh:
            json.dump(tarea, fh, indent=2, ensure_ascii=False)
        r = subprocess.run(
            ["python3", "scripts/tasks.py", "validate"], capture_output=True, text=True
        )
        detectado = "T-998" in r.stdout
        check(f"duplicado: {nombre}", detectado == debe_fallar)
    os.remove(tmp)


# ── Orden cronológico del log ───────────────────────────────────────────────


def test_una_entrada_nueva_con_fecha_inventada_bloquea():
    """Lo que sí está en nuestra mano: no añadir fechas hacia atrás.

    El log es append-only, así que un desorden ya escrito no se puede corregir
    editando. Pero añadir una entrada con fecha anterior a la última sí se
    puede evitar, y por eso bloquea.
    """
    import json
    import subprocess
    import os

    tmp = "docs/tasks/backlog/T-997.json"
    base = {
        "id": "T-997",
        "title": "Prueba de orden",
        "why": "prueba",
        "scope": {"in": ["prueba"], "out": []},
        "dod": [{"check": "a", "verify": "make check"}],
    }

    def validar(log):
        base["log"] = log
        with open(tmp, "w", encoding="utf-8") as fh:
            json.dump(base, fh, indent=2, ensure_ascii=False)
        r = subprocess.run(
            ["python3", "scripts/tasks.py", "validate"], capture_output=True, text=True
        )
        return r.returncode, r.stdout

    def e(ts, action="note"):
        return {"ts": ts, "agent": "planner", "action": action, "note": "x"}

    # Última entrada hacia atrás: bloquea.
    rc, out = validar([e("2026-09-09T12:00:00Z", "created"), e("2026-09-09T11:00:00Z")])
    check(
        "entrada nueva con fecha anterior bloquea",
        rc != 0 and "anterior a la previa" in out,
        f"rc={rc}",
    )

    # Salto heredado en medio, con entradas posteriores en orden: solo avisa.
    rc, out = validar(
        [
            e("2026-09-09T12:00:00Z", "created"),
            e("2026-09-09T11:00:00Z"),
            e("2026-09-09T13:00:00Z"),
        ]
    )
    check(
        "salto heredado solo avisa",
        rc == 0 and "cronológicos heredados" in out,
        f"rc={rc}",
    )

    # Log en orden: ni error ni aviso para esta tarea.
    rc, out = validar([e("2026-09-09T12:00:00Z", "created"), e("2026-09-09T13:00:00Z")])
    check(
        "log en orden no genera aviso",
        rc == 0 and "T-997" not in out,
        f"rc={rc}",
    )

    os.remove(tmp)


# ── Las tareas reales del repo ──────────────────────────────────────────────

def test_las_tareas_del_repo_son_validas():
    """El repo debe estar siempre en verde: es la puerta de calidad."""
    import io
    import contextlib

    salida = io.StringIO()
    codigo = 0
    try:
        with contextlib.redirect_stdout(salida):
            tasks.cmd_validate()
    except SystemExit as e:
        codigo = e.code or 0
    check(
        "las tareas del repo validan",
        codigo == 0,
        salida.getvalue().strip()[:300],
    )


if __name__ == "__main__":
    print("\nDetección de comandos genéricos")
    test_detecta_comandos_genericos()
    test_acepta_comandos_que_senalan_un_test()

    print("\nAlias y normalización")
    test_alias_reconoce_el_mismo_comando_disfrazado()
    test_normaliza_espacios()

    print("\nOrden cronológico del log")
    test_una_entrada_nueva_con_fecha_inventada_bloquea()

    print("\nDuplicados en el DoD")
    test_duplicado_exacto_se_detecta_aunque_no_sea_generico()

    print("\nTareas del repositorio")
    test_las_tareas_del_repo_son_validas()

    print()
    if fallos:
        print(f"{len(fallos)} fallos: {', '.join(fallos)}")
        sys.exit(1)
    print("todo en verde")
