---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# No escribir criptografía propia

## Contexto y planteamiento del problema

El producto es una herramienta de custodia de secretos. Un error criptográfico
no es un bug: es la pérdida total de la propiedad que el usuario compró. Hay
que decidir qué se implementa y qué se toma prestado.

## Condicionantes

* Sin auditoría externa disponible (no hay presupuesto)
* Mangel está aprendiendo criptografía aplicada, no la domina aún
* El Shamir Secret Sharing es un algoritmo trivial de escribir y **fácil de
  escribir mal** (aritmética en cuerpos finitos, fugas por canal lateral)

## Opciones consideradas

* Orquestar únicamente primitivas de librerías auditadas y mantenidas
* Implementar las primitivas para aprender, con tests exhaustivos

## Resultado de la decisión

Opción elegida: **orquestar primitivas auditadas**. Nunca se implementa una
primitiva criptográfica en este proyecto.

Concretamente: Argon2id, HKDF-SHA256 y AES-256-GCM del ecosistema RustCrypto;
y para el reparto de umbral, una librería existente en lugar de un Shamir
propio.

Esto ya estaba escrito en el análisis de costes del plan original de Eternia:
*"no estamos inventando criptografía, estamos orquestando primitivas
probadas"*.

### Consecuencias

* Bueno, porque el riesgo criptográfico se traslada a código que sí ha sido
  revisado por especialistas.
* Bueno, porque permite decir con honestidad ante el jurado qué está auditado
  y qué no.
* Malo, porque se aprende menos criptografía de la que se aprendería
  implementándola. Se compensa estudiando las primitivas y escribiendo los
  tests contra vectores oficiales, sin cargar el riesgo en el producto.
* Malo, porque se depende de la salud de esas librerías. Aceptable: son las
  más usadas del ecosistema.

### Confirmación

Toda primitiva viene de una dependencia declarada en `Cargo.toml`.
La corrección se comprueba contra **vectores de prueba oficiales**, no solo
contra sí misma: RFC 5869 (HKDF), RFC 9106 (Argon2id), NIST CAVP (AES-GCM).
Ver `crates/core/tests/vectors.rs`. Un sistema puede ser perfectamente
coherente consigo mismo y estar mal.

Corolario ya aplicado: el prototipo en Python derivaba subclaves con
`sha256(master_key || etiqueta)`. Al portarlo se sustituyó por HKDF-SHA256,
que es la construcción diseñada para eso.

## Más información

Sin auditoría externa, no se reclaman garantías fuertes en la documentación.
Se es explícito sobre lo que no ha sido verificado por terceros.
