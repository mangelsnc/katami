---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# Todo el desarrollo en contenedores

## Contexto y planteamiento del problema

Mangel pidió explícitamente no instalar el toolchain en su máquina. Además, el
criterio 5 del concurso exige binarios verificables y build reproducible, lo
que requiere un entorno de compilación determinista.

## Condicionantes

* Requisito del usuario: nada instalado localmente
* Criterio 5: build reproducible y verificable por un tercero
* Docker disponible en la máquina de desarrollo

## Opciones consideradas

* Contenedores con toolchain pineado
* Instalación local con `rustup` y versión fijada
* Nix

## Resultado de la decisión

Opción elegida: **contenedores con toolchain pineado** en
`rust-toolchain.toml` y `docker/Dockerfile.dev`.

Esto no es solo comodidad: un entorno de build containerizado y determinista
**es** la evidencia que pide el criterio 5. Un tercero puede reproducir la
build sin fiarse de la máquina de nadie.

### Consecuencias

* Bueno, porque la máquina del desarrollador queda limpia.
* Bueno, porque la build es idéntica en local y en CI, y verificable por
  cualquiera.
* Malo, porque cada invocación de `cargo` arranca un contenedor: hay latencia.
  Se mitiga con volúmenes persistentes para el registry y el directorio
  `target`.
* Malo, porque la build final para macOS y Windows no se puede hacer del todo
  en contenedores Linux (firma, webview del sistema). Pendiente de resolver;
  probablemente CI con *runners* nativos vía GitHub Actions.

### Confirmación

`make test` y `make lint` no requieren nada instalado más que Docker.
Cambiar el canal en `rust-toolchain.toml` cambia los binarios, por lo que la
versión forma parte del contrato de reproducibilidad.

## Más información

Nix daría reproducibilidad más fuerte, pero añade una curva de aprendizaje
propia que no cabe en el presupuesto de horas. Reconsiderable si la
reproducibilidad con Docker resulta insuficiente.
