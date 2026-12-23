#!/usr/bin/env bash
# Read-only Raspberry Pi readiness report. Does not install or alter services.
set -u
printf '%s\n' '=== Nyx-Pi: comprobación previa ==='
printf 'Arquitectura: '; uname -m
printf 'Kernel: '; uname -sr
if [ -r /etc/os-release ]; then
  . /etc/os-release
  printf 'Sistema: %s\n' "${PRETTY_NAME:-desconocido}"
fi
if [ -r /proc/device-tree/model ]; then
  printf 'Modelo: '; tr -d '\0' < /proc/device-tree/model; printf '\n'
else
  printf '%s\n' 'Modelo Raspberry Pi: no detectado'
fi
for cmd in python3 nmcli systemctl bluetoothctl nginx sudo; do
  if command -v "$cmd" >/dev/null 2>&1; then
    printf '[OK] %s: %s\n' "$cmd" "$(command -v "$cmd")"
  else
    printf '[FALTA] %s\n' "$cmd"
  fi
done
if command -v python3 >/dev/null 2>&1; then
  python3 --version
  if python3 -c 'import venv' >/dev/null 2>&1; then
    printf '%s\n' '[OK] módulo venv disponible (la creación real aún debe comprobarse)'
  else
    printf '%s\n' '[FALTA] módulo venv'
  fi
fi
if [ -d /sys/class/net/wlan0 ]; then
  printf '%s\n' '[OK] interfaz wlan0 presente'
else
  printf '%s\n' '[AVISO] wlan0 no está presente; el proyecto usa ese nombre fijo'
fi
printf '%s\n' '[AVISO] Este informe no verifica la seguridad, conectividad, pantalla ni recuperación.'
printf '%s\n' '[AVISO] Consulte deployment/RASPBERRY-PI.md antes de activar el proyecto.'
