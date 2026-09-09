---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# Local-first sin servidor ni cuentas

## Contexto y planteamiento del problema

Eternia se diseñó originalmente como SaaS: servidor, cuentas, suscripciones,
un share en custodia de la empresa y escrow notarial. Para #cryptograFREE hay
que decidir qué arquitectura tiene la herramienta y, sobre todo, **qué queda
fuera**, porque lo que se presente será público de forma irrevocable.

## Condicionantes

* Regla 1: publicación irrevocable, con espejo permanente de RootedCON
* Criterio 1: impacto en anonimato y privacidad, el de mayor peso
* Existe un proyecto comercial futuro que Mangel no quiere canibalizar
* SMS, IVR y push exigen infraestructura, personal y coste recurrente

## Opciones consideradas

* Local-first puro: sin servidor, sin cuentas, sin red obligatoria
* Núcleo local con servidor opcional autoalojable

## Resultado de la decisión

Opción elegida: **local-first puro**. Ni servidor, ni cuentas, ni login, ni
red obligatoria.

Queda **fuera del proyecto del concurso**: check-in por SMS / IVR / push,
servidor, cuentas, suscripciones y pagos, share en custodia de la empresa,
escrow notarial, portal B2B, SSO/SAML, API pública, anclaje en blockchain, y
verificación humana de defunción operada por una empresa.

Esto no se reserva por estrategia comercial: **no cabe** en una herramienta
local-first. Que además deje espacio al producto comercial futuro (modelo
Bitwarden) es una consecuencia, no el motivo.

### Consecuencias

* Bueno, porque elimina el riesgo existencial del diseño original: sin
  servidor no hay falso positivo automático, ni infraestructura que incautar,
  comprar u obligar.
* Bueno, porque maximiza el criterio 1: no hay operador que pueda ver nada.
* Bueno, porque no hay coste recurrente, así que la herramienta puede
  sobrevivir al interés de su autor.
* Malo, porque no hay notificaciones fiables al titular fuera de la app. Es la
  raíz del compromiso del ADR 0005.
* Malo, porque la distribución de shares y renovaciones queda a cargo del
  usuario (por los canales que ya use). El kit imprimible es la red de
  seguridad.
* **Irreversible:** lo publicado no se puede retirar (ADR 0001). La frontera
  de este ADR debe estar decidida **antes** de hacer público el repo.

### Confirmación

El núcleo no tiene dependencias de red ni cliente HTTP. Comprobable
inspeccionando `Cargo.toml`: ninguna dependencia de red en `crates/core`.

## Más información

En el plan original de Eternia, la mitigación al riesgo "la startup no
sobrevive décadas" ya era *núcleo open source MIT + kit de emergencia offline
+ portabilidad total*. Esta arquitectura estaba descrita allí como plan de
contingencia; aquí pasa a ser el producto.
