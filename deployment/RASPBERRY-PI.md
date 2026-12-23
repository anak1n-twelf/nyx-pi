# Preparación para Raspberry Pi

Esta copia se ha probado en una Raspberry Pi 4 con Omarchy/Linux ARM64: el manager, la API REST, el escaneo Wi-Fi y la terminal WebSocket responden a través de Nginx con TLS y autenticación Basic. La pantalla física y el watchdog de recuperación no se han habilitado en esta instalación.

## Comprobación inicial sin cambios

En la Raspberry Pi, desde la raíz del proyecto:

```bash
bash deployment/preflight.sh
```

El informe no instala paquetes, modifica la red ni activa servicios. Se espera Linux ARM64 (`aarch64`), Python 3, NetworkManager (`nmcli`), systemd, BlueZ y, para el proxy previsto, nginx. Las rutas y unidades existentes suponen el usuario `nyx`, `/home/nyx/nyx-manager`, la interfaz `wlan0` y un entorno virtual `.venv`. La pantalla es opcional y requiere además hardware y configuración específicos: consulte `deployment/boot/config-snippet.txt` y `deployment/systemd/nyx-display.service`. ARM de 32 bits y otros modelos no están verificados.

Se ha comprobado la resolución de las dependencias fijadas para CPython 3.11 y ARM64 con ruedas manylinux compatibles con glibc 2.28; esto no equivale a ejecutarlas en la Pi. En particular, Pillow necesita una plataforma más reciente que manylinux2014 en esa combinación.

Para estudiar las dependencias sin modificar el Python del sistema, se puede crear un entorno virtual y ejecutar `python -m pip install -r requirements.lock.txt` dentro de él. Compruebe primero que existen ruedas o dependencias de compilación compatibles con la versión de Python y la arquitectura de su Pi. No active los servicios automáticamente tras instalar paquetes.

## Despliegue web seguro

- `nyx-manager.service` escucha solo en el socket Unix `/run/nyx-manager/nyx-manager.sock`, con permisos restringidos para Nginx.
- Nginx termina TLS y aplica autenticación Basic a dashboard, API y WebSocket.
- El firewall debe permitir `443/tcp` únicamente desde la LAN confiable.
- Las credenciales web, el archivo htpasswd y la clave privada TLS viven en `/etc/nyx-manager` y nunca en el repositorio.
- El usuario `nyx` solo recibe reglas sudoers para helpers concretos; no debe tener sudo general.
- Deja `nyx-wifi-watchdog` y `nyx-display` deshabilitados hasta comprobar sus dependencias y hardware.

## Bloqueos antes del despliegue

- **Seguridad:** el servicio web existente escucha en todas las interfaces y ofrece una terminal de comandos sin autenticación suficiente. El proxy nginx tampoco configura autenticación ni TLS. Las comprobaciones de IP y origen no son una barrera de autenticación, y se confía en cabeceras reenviadas por el cliente. No lo exponga a Internet ni a redes compartidas; corregir autenticación, confianza en proxy y acceso a API/WebSocket antes de desplegarlo. Enlazar Uvicorn a loopback por sí solo no protege nginx.
- **Escaneo Wi-Fi incompleto:** el código y el watchdog esperan `/usr/local/sbin/nyx-wifi-scan`, pero el helper no está incluido en este repositorio. El escaneo y la caché para recuperación no están completos; la API puede informar éxito aunque el comando falle.
- **Recuperación no provisionada:** se requiere crear y comprobar manualmente el perfil NetworkManager `nyx-setup` y la configuración local descrita en `deployment/config/recovery-network.md`. El repositorio no incluye un instalador completo. Mantenga acceso físico o por Ethernet antes de experimentar con Wi-Fi.
- **Cambio de Wi-Fi:** el helper actual puede eliminar el perfil previo del mismo SSID si falla la conexión y pasa la contraseña como argumento de proceso. Revisar y corregir antes de usarlo con credenciales reales.
- **Despliegue incompleto:** hay que revisar rutas, permisos, reglas sudoers, helpers, unidad de pantalla y configuración de red frente al sistema objetivo. No copie ni habilite indiscriminadamente las unidades incluidas.

No almacene credenciales en el repositorio. Haga una copia de seguridad y pruebe primero en una Pi de laboratorio, con acceso local y una red aislada.
