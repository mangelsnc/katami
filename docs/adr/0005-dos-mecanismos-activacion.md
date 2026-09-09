---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# Dos mecanismos de activación de recuperación

## Contexto y planteamiento del problema

El diseño original de Eternia (SaaS) usaba un *dead man's switch* con servidor:
check-in periódico del titular por email, push, SMS y llamada, con escalado a
contactos de emergencia. Un núcleo que debe funcionar sin red no puede
sostener eso. Hay que decidir cómo se habilita una recuperación.

El análisis de riesgos del plan original marcaba el **falso positivo**
—activación estando el titular vivo— como riesgo catastrófico y existencial.

## Condicionantes

* Sin infraestructura, nada puede "despertarse solo" si el titular deja de
  abrir la app. (No es una prohibición de las bases: es la consecuencia de
  elegir un núcleo que funcione sin red — ADR 0007)
* SMS, IVR y push exigen contratos y coste recurrente, así que no pueden ser
  requisito del modo básico. Sí están disponibles para quien aloje el
  compañero opcional con sus propias credenciales (ADR 0008)
* Mangel pidió explícitamente que existan **ambos** mecanismos, seleccionables
* Un falso positivo revela secretos: es el peor fallo posible del producto

## Opciones consideradas

* Solo custodios como reloj (sin temporizador)
* Solo DMS por inactividad
* Ambos, seleccionables por paquete

## Resultado de la decisión

Opción elegida: **ambos, seleccionables por paquete**, compartiendo tres
salvaguardas comunes que son lo que hace la herramienta segura:

1. **Quórum**: k de n custodios deben concurrir
2. **Retardo criptográficamente forzado** entre solicitud y reconstrucción
3. **Ventana de veto**: el titular cancela desde cualquier dispositivo con su clave

**Mecanismo A — Custodios como reloj (predeterminado).** No hay temporizador.
La recuperación la inician los custodios; las salvaguardas hacen el resto.

**Mecanismo B — DMS mínimo, con el temporizador en los custodios.** El titular
emite renovaciones firmadas con vigencia limitada y las distribuye. El cliente
de cada custodio comprueba al abrirse si la suya caducó; si sí, ese custodio
queda habilitado para iniciar la recuperación. El temporizador no vive en el
equipo del titular ni en un servicio central, porque el núcleo debe funcionar
sin red y ninguno de los dos podría despertarse solo.

Si el usuario aloja el compañero opcional (ADR 0008), las renovaciones y los
avisos viajan por él, y recupera el **escalado multicanal** del diseño original
de Eternia (`PLAN.md` §5.1): aviso por email, SMS y llamada, con escalado a
contactos de emergencia, usando sus propias credenciales de proveedor.

Sin compañero, el mecanismo funciona igual pero la distribución y el aviso son
manuales: la aplicación genera lo que hay que enviar y el usuario lo reparte.
El camino manual no es una versión degradada, es el camino principal
(ADR 0008).

### Consecuencias

* Bueno, porque el mecanismo A elimina el falso positivo por completo: nadie
  muere por un email en spam.
* Bueno, porque en el B una **vigencia caducada no revela nada por sí sola**:
  sigue exigiendo quórum, retardo y veto. Un viaje largo o un hospital no
  filtran el secreto.
* Bueno, porque convierte la ausencia de servidor en propiedad de seguridad:
  no hay nada que incautar, comprar ni obligar.
* Malo, porque el DMS multicanal reintroduce el riesgo de falso positivo que
  el mecanismo A eliminaba. Las tres salvaguardas lo contienen: una
  notificación perdida no revela nada sin quórum, retardo y veto.
* Malo, porque el B **exige que el titular renueve**, que es exactamente la
  carga que el A elimina. Es un intercambio, no una mejora: de ahí que sea
  opcional y que A sea el predeterminado. Debe avisarse en el onboarding.
* Malo, porque son dos caminos que mantener y probar en ~200 h. El B reutiliza
  quórum, retardo y veto del A; si el tiempo aprieta, se recorta el B a su
  forma mínima antes de tocar el A.

### Confirmación

Tests que cubran: vigencia vigente no habilita; caducada habilita pero no
revela sin quórum ni retardo; la pausa por viaje extiende la vigencia; relojes
desincronizados entre custodios no rompen ni adelantan la verificación.

## Más información

Pendiente de diseñar (paso 5 del plan): formato y distribución de las
renovaciones firmadas, y comportamiento cuando los custodios discrepan sobre
la vigencia. Es la pieza de diseño más delicada del proyecto.
