# Preparación para Raspberry Pi

Esta copia se ha probado en una Raspberry Pi 4 con Omarchy/Linux ARM64: el manager, la API REST, el escaneo Wi-Fi y la terminal WebSocket responden a través de Nginx con TLS y autenticación Basic. La pantalla física no se ha habilitado en esta instalación.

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
- Instala el onboarding Wi-Fi sin pantalla con `deployment/onboarding/install.sh`; no actives `nyx-wifi-watchdog` a mano. Deja `nyx-display` deshabilitado hasta comprobar el hardware.
- En `deployment/nginx/nyx`, cambia `192.168.1.0/24` por tu red.

## Bloqueos antes del despliegue

- **Seguridad:** el manager de Python no tiene login propio y ofrece una terminal. Úsalo solo detrás del nginx incluido, que pone TLS, contraseña y el límite a la red local. No lo expongas a Internet ni a redes compartidas.
- **Onboarding y recuperación Wi-Fi:** `deployment/onboarding/install.sh` (necesita `dnsmasq`, `iw` y NetworkManager). Consulta `deployment/config/recovery-network.md`.
- **Sin instalador del manager:** hay que copiar a mano las rutas, permisos, reglas sudoers, helpers y unidades, y revisarlos frente a tu sistema. No copies ni habilites las unidades sin mirarlas.

No almacene credenciales en el repositorio. Haga una copia de seguridad y pruebe primero en una Pi de laboratorio, con acceso local y una red aislada.
