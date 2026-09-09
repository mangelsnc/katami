---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# Tauri + Rust como stack del cliente

## Contexto y planteamiento del problema

El concurso exige funcionamiento en Windows, macOS y GNU/Linux con **binarios
verificables y build reproducible**, y puntúa la facilidad de uso para público
no técnico por delante de la calidad técnica. Hay que elegir un stack que
sirva a ambos criterios a la vez.

## Condicionantes

* Regla 2: los tres sistemas operativos, build reproducible documentada
* Criterio 2 (usabilidad) pesa más que el 3 (calidad técnica)
* Criterio 5: verificabilidad de los binarios
* Mangel: fuerte en frontend web, **sin experiencia previa en Rust**
* ~200 h de presupuesto total

## Opciones consideradas

* Tauri (Rust + frontend web)
* Rust nativo con egui o iced
* Go + Wails o Fyne
* Electron

## Resultado de la decisión

Opción elegida: **Tauri**.

La falta de experiencia en Rust es una barrera menor de lo que parece aquí
porque no se escribe criptografía: se orquestan librerías auditadas (ver ADR
0004). El frontend es web, que es el terreno fuerte de Mangel y donde se gana
el criterio 2.

### Consecuencias

* Bueno, porque los binarios son pequeños y la build reproducible es factible
  (criterio 5).
* Bueno, porque el ecosistema RustCrypto cubre todas las primitivas necesarias
  con implementaciones mantenidas.
* Malo, porque hay curva de aprendizaje de Rust. Se mitiga construyendo el
  núcleo primero, con tests, para que la curva caiga al principio del proyecto.
* Malo, porque Tauri depende del webview del sistema, que varía entre SO. Hay
  que probar en los tres de verdad, no asumir paridad.

### Confirmación

`make build-all` produce binarios para los tres objetivos.
`make verify-repro` comprueba que dos builds del mismo commit son idénticas.

## Pros y contras de las opciones

### Rust nativo (egui/iced)

* Bueno, porque no hay webview: máxima verificabilidad y menos superficie.
* Malo, porque pulir la UI cuesta mucho más, y el pulido **es** el criterio 2.

### Go + Wails

* Bueno, porque la compilación cruzada a los tres SO es trivial.
* Malo, porque su historia de builds reproducibles y su ecosistema de
  *verifiable secret sharing* son más flojos que los de Rust.

### Electron

* Bueno, porque es la vía más rápida para una UI pulida.
* Malo, porque los binarios son enormes y el argumento de verificabilidad ante
  el jurado se debilita mucho.
