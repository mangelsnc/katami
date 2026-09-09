# Eternia

Reparte un secreto entre personas de tu confianza, de forma que ninguna pueda
leerlo sola y un grupo suficiente pueda recuperarlo cuando haga falta.

Funciona sin red y sin cuentas. Ningún operador —tampoco quien lo escribe—
puede leer lo que guardas.

> **Estado: en desarrollo.** Ahora mismo solo existe el núcleo criptográfico.
> No lo uses todavía para secretos reales. No ha sido auditado por terceros.

## El problema

Hay secretos que tienen que sobrevivir a la pérdida de un dispositivo, o a su
dueño: la frase de recuperación de una cartera, la contraseña maestra del
gestor, claves de firma, documentos, instrucciones.

Hoy las opciones son malas. Confiar en una empresa, que puede cerrar, ser
comprada o ser obligada a entregar lo que guarda. O imprimir un papel y
esconderlo, que se pierde, se quema, o lo encuentra quien no debía.

## Cómo funciona

El secreto se cifra y se parte en fragmentos que se reparten entre custodios
—las personas que elijas—. Hacen falta *k* de *n* para reconstruirlo: un solo
fragmento no revela nada.

Cuando alguien necesita recuperar el secreto, se abre una ceremonia con tres
salvaguardas:

- **Quórum:** hace falta que concurran suficientes custodios.
- **Retardo forzado:** entre la solicitud y la reconstrucción pasa un tiempo.
- **Ventana de veto:** durante ese tiempo puedes cancelarla desde cualquier
  dispositivo que tenga tu clave.

## Criptografía

Aquí no se inventa criptografía. Se orquestan primitivas auditadas:

| Para | Se usa |
|---|---|
| Contraseña → clave | Argon2id (t=3, 64 MiB, p=4) |
| Derivar subclaves | HKDF-SHA256 |
| Cifrar cada item | AES-256-GCM |

Cada item se cifra con su propio nonce y queda ligado a su contexto mediante
datos autenticados, de modo que no se puede reubicar en otro paquete.

La corrección de las primitivas se comprueba contra vectores de prueba
oficiales (RFC 5869 para HKDF, RFC 9106 para Argon2id, NIST CAVP para
AES-GCM), no solo contra sí mismas: un sistema puede ser perfectamente
coherente consigo mismo y estar mal.

## Desarrollo

Todo ocurre en contenedores. No hace falta instalar Rust en tu máquina.

```sh
docker compose build dev
docker compose run --rm dev cargo test
docker compose run --rm dev cargo clippy --all-targets -- -D warnings
```

El toolchain está fijado en `rust-toolchain.toml`. Está pineado a propósito:
los binarios reproducibles exigen un compilador determinista.

## Licencia

MIT. Ver [LICENSE](LICENSE).
