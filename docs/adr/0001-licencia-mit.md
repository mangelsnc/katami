---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# Licencia MIT para todo el proyecto

## Contexto y planteamiento del problema

Las bases de #cryptograFREE exigen una licencia permisiva aprobada por la OSI
(mencionan MIT o Apache 2.0) y que la herramienta presentada **permanezca
pública de forma irrevocable**, con espejo permanente en manos de RootedCON.
Hay que elegir cuál y entender qué implica.

## Condicionantes

* Regla 1 del concurso: licencia permisiva OSI, publicación irrevocable
* Existe un proyecto comercial futuro (servicios gestionados) que no debe
  quedar bloqueado por la licencia del núcleo
* Las dependencias elegidas son del ecosistema RustCrypto (MIT/Apache-2.0)

## Opciones consideradas

* MIT
* Apache 2.0
* Doble licencia MIT OR Apache-2.0

## Resultado de la decisión

Opción elegida: **MIT**, por ser la más corta y comprensible de las tres, sin
cláusulas de patentes ni de atribución extendida que compliquen la lectura a
quien audite la propuesta. Compatible con todas las dependencias actuales.

Apache 2.0 aporta concesión explícita de patentes, que en un proyecto sin
cartera de patentes ni socios corporativos no compra nada. La doble licencia
es el idioma de las *crates* publicadas en crates.io, no de una aplicación
final.

### Consecuencias

* Bueno, porque no impide construir servicios comerciales encima (modelo
  Bitwarden: núcleo abierto, servicios gestionados aparte).
* Bueno, porque es la licencia que un jurado reconoce sin leerla.
* Malo, porque cualquiera puede tomar el código y cerrar un producto derivado
  sin devolver nada. Se acepta: es el precio de cumplir la regla 1.
* **Irreversible en la práctica:** lo que se publique bajo MIT y quede en el
  espejo de RootedCON no se puede retirar. Ver ADR 0007 para la frontera de
  qué se publica.

### Confirmación

`LICENSE` en la raíz y `license = "MIT"` en el workspace de Cargo.
Comprobable con `make check-license`.
