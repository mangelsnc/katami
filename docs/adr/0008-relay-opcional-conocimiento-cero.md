---
status: proposed
date: 2026-09-09
deciders: [mangel]
---

# Relay opcional de conocimiento cero

## Contexto y planteamiento del problema

El núcleo funciona sin red (ADR 0007), pero eso deja dos problemas prácticos
sin resolver:

1. **Distribución de fragmentos.** Reparto entre cinco custodios significa
   hacer llegar cinco ficheros a cinco personas. Sin ayuda, el usuario recurre
   a WhatsApp o email, que es exactamente donde no deberían estar.
2. **Notificación en el mecanismo B** (ADR 0005). Las renovaciones firmadas
   tienen que llegar a los custodios, y la ventana de veto solo protege si el
   titular se entera de que alguien ha iniciado una recuperación.

Las bases permiten infraestructura de red, y «red» e «Internet» son categorías
puntuables del criterio 4.

## Condicionantes

* El núcleo debe seguir funcionando **completo** sin relay (ADR 0007)
* Ningún componente debe poder leer secretos del usuario
* El relay debe ser autoalojable: nadie debe depender de una instancia que
  controle el autor
* ~200 h de presupuesto total, y el relay es lo primero que se recorta
* Regla 4 del concurso: estrictamente legal, sin tocar sistemas de terceros

## Opciones consideradas

* Relay propio, mínimo, autoalojable
* Apoyarse en relays públicos existentes (Nostr)
* No resolverlo: que el usuario distribuya como pueda

## Resultado de la decisión

Propuesta: **relay propio, mínimo y autoalojable**, en un *crate* separado del
núcleo.

Reglas que lo definen, y que son el punto de la decisión:

* **Solo mueve blobs cifrados.** No descifra, no valida contenido, no conoce
  el umbral ni quién es custodio de qué.
* **Sin cuentas.** Los buzones se direccionan por una clave pública; no hay
  registro ni identidad que correlacionar.
* **Sin persistencia larga.** Los blobs caducan; el relay no es un almacén.
* **Degradación explícita:** si el relay no responde, la aplicación lo dice y
  ofrece la vía manual. Nunca se queda esperando.
* **Instancia por defecto: ninguna.** El usuario introduce la suya o usa el
  modo manual. No se distribuye la aplicación apuntando a un servidor del autor.

### Consecuencias

* Bueno, porque resuelve la distribución de fragmentos sin que el usuario los
  mande por canales inseguros.
* Bueno, porque da al mecanismo B una notificación real, que es lo que hace
  que la ventana de veto sirva de algo.
* Bueno, porque cubre las categorías «red» e «Internet» del criterio 4 sin
  ceder nada del criterio 1.
* Malo, porque el relay ve **metadatos**: qué buzones reciben tráfico y cuándo.
  Eso es un canal de correlación real, y hay que documentarlo con honestidad en
  lugar de fingir que un relay de conocimiento cero no observa nada.
* Malo, porque es más código que mantener y probar, y llega después del núcleo.
* Malo, porque autoalojar es una barrera para el público no técnico
  (criterio 2). Por eso el modo manual no puede ser el camino degradado, sino
  un camino de primera clase.

### Confirmación

* `make check-no-network` sigue pasando: el núcleo no gana dependencias de red.
* El relay vive en su propio *crate*; el núcleo no lo referencia.
* Tests de la aplicación con el relay caído: debe funcionar y avisar.
* Un test debe demostrar que el relay no puede reconstruir nada de lo que pasa
  por él.

## Pros y contras de las opciones

### Relays públicos existentes (Nostr)

* Bueno, porque no hay infraestructura que mantener y la red ya existe.
* Malo, porque los metadatos quedan en manos de terceros no elegidos.
* Malo, porque añade una dependencia externa cuya disponibilidad no controlamos
  para una herramienta que debe durar años.

### No resolverlo

* Bueno, porque es gratis y mantiene el alcance mínimo.
* Malo, porque el usuario acabará mandando fragmentos por WhatsApp. Un diseño
  que ignora lo que la gente hará de verdad no está terminado.

## Más información

Pendiente de diseñar: formato de los blobs, direccionamiento de buzones,
política de caducidad, y qué se hace cuando dos custodios discrepan sobre la
vigencia de una renovación (ADR 0005).

**Estado `proposed` a propósito:** el protocolo no está diseñado. No se
implementa nada del relay hasta que este ADR pase a `accepted`.
