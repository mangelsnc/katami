---
status: proposed
date: 2026-09-09
deciders: [mangel]
---

# Compañero autoalojado opcional

## Contexto y planteamiento del problema

El núcleo funciona sin red (ADR 0007), pero eso deja cuatro problemas
prácticos sin resolver:

1. **Distribución de fragmentos.** Repartir entre cinco custodios significa
   hacer llegar cinco ficheros a cinco personas. Sin ayuda, el usuario recurre
   a WhatsApp o email, que es exactamente donde no deberían estar.
2. **Notificación al titular.** La ventana de veto solo protege si el titular
   se entera de que alguien ha iniciado una recuperación. Sin aviso, no hay
   defensa: es una salvaguarda sobre el papel.
3. **Renovaciones del mecanismo B** (ADR 0005). Tienen que llegar a los
   custodios periódicamente, durante años.
4. **Custodia a largo plazo.** Nadie recuerda comprobar en 2031 que un
   fragmento generado en 2026 sigue siendo válido.

> **Segunda corrección (2026-09-09).** La versión anterior de este ADR trataba
> el componente como un simple transporte de blobs, y descartaba SMS, IVR y
> push por «coste recurrente e infraestructura». Ese razonamiento asumía que el
> servidor lo operaría el autor. **No es así:** lo aloja el propio usuario, con
> sus credenciales.
>
> Eso disuelve las dos objeciones a la vez. Quien aloja es quien ya tiene los
> secretos, así que no se añade ningún operador de confianza. Y el coste es de
> quien decide asumirlo. El escalado multicanal del `PLAN.md` §5.1 —descartado
> dos veces por premisas equivocadas— vuelve a estar disponible.

## Condicionantes

* El núcleo debe funcionar **completo** sin el compañero (ADR 0007)
* Ningún componente debe poder leer los secretos del usuario
* Criterio 2 (usabilidad para no técnicos) pesa **más** que la calidad técnica:
  autoalojarse es una barrera que la mayoría no cruzará
* ~200 h de presupuesto total, y esto es lo primero que se recorta
* Regla 4: estrictamente legal, sin tocar sistemas de terceros

## Opciones consideradas

* **Compañero autoalojado opcional, con camino manual equivalente**
* Relay mínimo que solo mueve blobs
* Relays públicos existentes (Nostr)
* No resolverlo

## Resultado de la decisión

Propuesta: un **compañero opcional, autoalojado por el propio usuario**,
distribuido como imagen Docker con un comando de arranque, en un *crate*
separado del núcleo.

### Lo que hace

* **Distribuye** fragmentos y renovaciones a los custodios.
* **Notifica al titular** cuando alguien inicia una recuperación, que es lo que
  da sentido a la ventana de veto.
* **Escalado multicanal del DMS** (email, SMS, llamada), con las credenciales
  del proveedor que ponga quien lo aloja. Recupera el diseño de `PLAN.md` §5.1.
* **Recuerda la verificación periódica** de fragmentos, sin reconstruir nada.

### La regla que lo gobierna: el camino manual es de primera clase

**Todo lo que hace el compañero se puede hacer a mano, y la aplicación te
lleva de la mano para hacerlo.** Genera los ficheros, los QR y los textos que
haya que enviar; el usuario los distribuye por donde quiera.

El compañero **automatiza lo que ya se podía hacer. No habilita nada nuevo.**

Esto no es una concesión: es lo que protege el criterio 2. Una herramienta cuya
función esencial vive detrás de «levanta un Docker y contrata Twilio» está
excluyendo al público que el concurso valora más. El único privilegio real del
modo autoalojado es la **automatización desatendida** —avisos que llegan sin
que nadie los mande a mano—, y eso es comodidad, no capacidad.

Corolario práctico: **el modo manual es el que se prueba de verdad y el que se
demuestra al jurado.** Si el manual funciona, el automatizado es un extra; al
revés, no.

### Límites del compañero

* **Solo mueve blobs cifrados.** No descifra, no valida contenido, no conoce el
  umbral ni quién custodia qué.
* **Sin cuentas.** Buzones direccionados por clave pública: no hay registro que
  correlacionar.
* **Sin persistencia larga.** Los blobs caducan; no es un almacén.
* **Credenciales de terceros, del usuario.** Las claves de Twilio o del SMTP son
  suyas, viven en su instancia y no pasan por el núcleo ni por el autor.
* **Ninguna instancia por defecto.** La aplicación no se distribuye apuntando a
  ningún servidor: el usuario introduce la suya o usa el modo manual.
* **Degradación explícita.** Si el compañero no responde, la aplicación lo dice
  y ofrece la vía manual. Nunca se queda esperando.

### Consecuencias

* Bueno, porque elimina el operador de confianza sin renunciar a notificar: el
  operador es el propio titular.
* Bueno, porque devuelve el escalado multicanal, que era la pieza más pensada
  del diseño original de Eternia.
* Bueno, porque el coste recurrente lo asume quien lo elige, así que el
  proyecto puede sobrevivir sin ingresos.
* Bueno, porque cubre «red» e «Internet» del criterio 4 sin ceder criterio 1.
* Malo, porque **el compañero ve metadatos**: qué buzones reciben tráfico y
  cuándo. Es un canal de correlación real. Hay que documentarlo, no fingir que
  «conocimiento cero» significa que no observa nada. Mitiga —no elimina— que la
  instancia sea del propio usuario.
* Malo, porque el DMS multicanal **reintroduce el falso positivo** que el
  mecanismo A eliminaba (ADR 0005). Las tres salvaguardas siguen aplicando:
  quórum, retardo y veto. Una notificación perdida no revela nada por sí sola.
* Malo, porque son dos caminos que mantener y probar. Se acepta con una regla
  clara: el manual es el que se prueba primero y siempre.
* Malo, porque autoalojar nunca será trivial para quien no sabe qué es un
  puerto. Por eso no se apoya ninguna función esencial en él.

### Confirmación

* `make check-no-network` sigue pasando: el núcleo no gana dependencias de red.
* El compañero vive en su propio *crate*; el núcleo no lo referencia.
* Test de que la aplicación funciona **completa** con el compañero caído,
  ofreciendo el camino manual.
* Test de que el compañero no puede reconstruir nada de lo que pasa por él.
* Las credenciales de terceros nunca aparecen en el núcleo ni en sus tests.

## Pros y contras de las opciones

### Relay mínimo que solo mueve blobs

* Bueno, porque es la superficie más pequeña posible.
* Malo, porque desperdicia la oportunidad: si el usuario ya aloja algo, que
  también notifique cuesta poco más y resuelve el problema de la ventana de veto.

### Relays públicos existentes (Nostr)

* Bueno, porque no hay nada que alojar y la red ya existe.
* Malo, porque los metadatos quedan en manos de terceros no elegidos.
* Malo, porque añade una dependencia externa cuya disponibilidad no controlamos,
  en una herramienta que debe durar años.

### No resolverlo

* Bueno, porque es gratis y mantiene el alcance mínimo.
* Malo, porque el usuario acabará mandando fragmentos por WhatsApp. Un diseño
  que ignora lo que la gente hará de verdad no está terminado.

## Más información

Pendiente de diseñar (T-006): formato de los blobs, direccionamiento de
buzones, política de caducidad, protocolo de escalado del DMS, y qué se hace
cuando dos custodios discrepan sobre la vigencia de una renovación (ADR 0005).

Referencia de empaquetado: herramientas autoalojadas de un comando, tipo
Clawdbot — imagen Docker, configuración por variables de entorno, sin base de
datos externa.

**Estado `proposed` a propósito:** el protocolo no está diseñado. No se
implementa nada del compañero hasta que este ADR pase a `accepted`.
