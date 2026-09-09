---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# vsss-rs para el reparto de umbral

## Contexto y planteamiento del problema

El ADR 0004 prohíbe implementar criptografía propia, y el reparto de Shamir es
el caso de libro: el algoritmo se escribe en veinte líneas y **se escribe mal
con facilidad** (aritmética en cuerpos finitos, fugas por canal lateral en la
interpolación). Hay que elegir una librería.

Además, T-004 necesitará **verificación de fragmentos sin reconstruir el
secreto** (VSS), así que la elección debe cubrir hoy el reparto y mañana la
verificación, sin cambiar de dependencia a mitad del proyecto.

## Condicionantes

* Licencia compatible con MIT (ADR 0001)
* Mantenimiento activo: la herramienta debe durar años
* Debe soportar VSS para T-004, no solo Shamir plano
* El secreto a repartir es una clave simétrica de 32 bytes

## Opciones consideradas

* `vsss-rs`
* `sharks`
* `sss-rs`

## Resultado de la decisión

Opción elegida: **`vsss-rs` 6.0**.

Datos consultados el 2026-09-09: 1.794.868 descargas, última actualización
2026-07-31, licencia `Apache-2.0 OR MIT`.

Decisivo: incluye `feldman` y `pedersen`, esquemas de VSS que T-004 necesita.
Elegir `sharks` obligaría a cambiar de librería —o a implementar VSS a mano—
en la tarea siguiente.

Se usa la API sobre **GF(256)** (`Gf256::split_bytes` / `combine_bytes`), no la
genérica sobre cuerpos primos: el secreto es una tira de bytes, y GF(256)
reparte byte a byte sin imponer el tamaño de un escalar de curva elíptica.

### Consecuencias

* Bueno, porque el riesgo criptográfico queda en código revisado por
  especialistas, y la verificación de T-004 sale de la misma dependencia.
* Bueno, porque `zeroize` y `serde` vienen entre sus *features* por defecto,
  coherente con el tratamiento de material sensible del núcleo.
* Malo, porque arrastra un árbol de dependencias grande (curvas elípticas,
  `sha3`) del que solo se usa una parte. Aceptable: es el precio de tener VSS
  en la misma librería.
* Malo, porque GF(256) limita a **255 participantes**. Irrelevante para el caso
  de uso —nadie reparte entre 255 custodios—, pero hay que validarlo y dar un
  error claro en lugar de fallar por dentro.

### Confirmación

`grep -qE '^(vsss-rs|sharks|shamir)' crates/core/Cargo.toml` (criterio 4 del
DoD de T-003).

Los tests de `crates/core/tests/threshold.rs` comprueban las propiedades del
esquema, no la librería: que cualquier k reconstruye, que k-1 no revela nada,
y que los fragmentos sobreviven a la serialización.

## Pros y contras de las opciones

### sharks

* Bueno, porque es pequeña y de dependencias mínimas.
* Malo, porque **la última publicación es de 2021-03-14**: cinco años sin
  mantenimiento en una dependencia criptográfica.
* Malo, porque no ofrece VSS: obligaría a cambiar de librería en T-004.

### sss-rs

* Bueno, porque está mantenida (2025-04-27) y es MIT.
* Malo, porque tiene mucha menos adopción (35.465 descargas), lo que significa
  menos ojos sobre el código.
* Malo, porque tampoco ofrece VSS.
