---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# Núcleo local-first, sin operador de confianza

## Contexto y planteamiento del problema

Eternia se diseñó originalmente como SaaS: servidor, cuentas, suscripciones,
un share en custodia de la empresa y escrow notarial. Para #cryptograFREE hay
que decidir qué arquitectura tiene la herramienta y, sobre todo, **qué queda
fuera**, porque lo que se presente será público de forma irrevocable.

> **Corrección (2026-09-09).** La primera versión de este ADR afirmaba que las
> bases del concurso prohibían usar servidores. **Es falso.** Las bases no
> mencionan ninguna restricción sobre servidores o infraestructura de red; de
> hecho «red», «redes distribuidas» e «Internet» son tres de las once
> categorías válidas, y varias de las 16 ideas sugeridas requieren
> infraestructura. La restricción era una invención introducida al plantear las
> opciones del *dead man's switch*, no un requisito heredado.
>
> Lo que sí sigue en pie es el argumento de diseño, y es el que sostiene esta
> decisión ahora.

## Condicionantes

* Regla 1: publicación irrevocable, con espejo permanente de RootedCON
* Criterio 1 (impacto en privacidad y anonimato) es el de mayor peso
* Criterio 4 valora la cobertura de categorías y el carácter extremo a extremo,
  y «red» e «Internet» son categorías puntuables
* Un proyecto de concurso sin ingresos no puede sostener infraestructura
  indefinidamente
* SMS, IVR y push exigen contratos con proveedores y coste recurrente: no
  pueden ser requisito del modo básico, aunque sí opción para quien se aloje
  el compañero (ADR 0008)

## Opciones consideradas

* Local-first puro: sin red en absoluto
* **Núcleo local obligatorio + relay opcional autoalojable de conocimiento cero**
* SaaS con servidor propio obligatorio

## Resultado de la decisión

Opción elegida: **núcleo local obligatorio, más un relay opcional y
autoalojable que no puede leer nada** (detallado en el ADR 0008).

El principio que se conserva no es «sin servidor», sino **sin operador de
confianza**: ningún componente de la arquitectura debe poder leer los secretos
del usuario, ni ser un punto único cuya incautación o cierre rompa la
herramienta. Un relay que solo mueve blobs cifrados cumple eso.

La herramienta debe funcionar **completa y correctamente sin red**. El relay
añade comodidad (distribución de fragmentos, notificación de renovaciones), no
capacidad.

Queda **fuera del proyecto del concurso**: cuentas y login, suscripciones y
pagos, share en custodia de la empresa, escrow notarial, portal B2B, SSO/SAML,
anclaje en blockchain, y verificación humana de defunción operada por una
empresa.

Todo eso queda fuera porque exige una **empresa detrás**, no porque las bases
lo prohíban. Que además deje espacio al producto comercial futuro (modelo
Bitwarden) es una consecuencia, no el motivo.

**SMS, IVR y push no quedan fuera**: no pueden ser requisito del modo básico,
pero están disponibles para quien aloje el compañero opcional con sus propias
credenciales (ADR 0008). La diferencia es quién paga y quién opera: el usuario,
no el autor.

### Consecuencias

* Bueno, porque maximiza el criterio 1: no hay operador que pueda ver nada,
  con o sin relay.
* Bueno, porque el modo sin red elimina el falso positivo automático del
  diseño original: no hay infraestructura que decida que alguien ha muerto.
* Bueno, porque abre las categorías «red» e «Internet» al criterio 4 sin
  sacrificar el criterio 1.
* Bueno, porque el usuario puede autoalojar el relay o no usarlo: no hay nada
  que incautar, comprar u obligar que rompa la herramienta.
* Malo, porque hay dos caminos que probar (con red y sin ella), y el modo sin
  red debe seguir siendo el probado de verdad.
* Malo, porque diseñar el protocolo del relay consume presupuesto de horas.
  Es opcional a propósito: si el tiempo aprieta, se recorta el relay y el
  núcleo sigue siendo un producto completo.
* **Irreversible:** lo publicado no se puede retirar (ADR 0001). La frontera
  de este ADR debe estar decidida **antes** de hacer público el repo (T-005).

### Confirmación

`crates/core` no tiene dependencias de red: comprobable con
`make check-no-network`. Cualquier capacidad de red vive en un *crate* aparte,
de modo que la separación sea estructural y no una promesa.

Los tests del núcleo deben pasar sin acceso a red.

## Más información

En el plan original de Eternia, la mitigación al riesgo «la startup no
sobrevive décadas» ya era *núcleo open source MIT + kit de emergencia offline
+ portabilidad total*. Esa arquitectura estaba descrita allí como plan de
contingencia; aquí es el producto.

Protocolo y límites del compañero autoalojado:
[ADR 0008](0008-relay-opcional-conocimiento-cero.md).
