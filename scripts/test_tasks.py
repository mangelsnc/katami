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

    print("\nTareas del repositorio")
    test_las_tareas_del_repo_son_validas()

    print()
    if fallos:
        print(f"{len(fallos)} fallos: {', '.join(fallos)}")
        sys.exit(1)
    print("todo en verde")
