#!/usr/bin/env bash
# Instala ou atualiza o porteiro: ./instalar-porteiro.sh root@maquina
# Ele só escuta dentro da máquina; quem o abre para a internet é o Tailscale Funnel (ver docs/ONLINE.md).
set -euo pipefail
cd "$(dirname "$0")"
(cd ../rust/net && cargo build --release --bin porteiro)
t=$(mktemp -d); trap 'rm -r "$t"' EXIT
cp ocean-porteiro.service "$t/"; cp ../game/relay.conf "$t/"; cp ../rust/net/target/release/porteiro "$t/"; strip "$t/porteiro"
tar -C "$t" -cz . | ssh "$1" 'set -e; t=$(mktemp -d); tar -xz -C "$t"; cd "$t"
install -m 644 relay.conf /etc/ocean-porteiro.conf
install -m 755 porteiro /usr/local/bin/ocean-porteiro.new; mv /usr/local/bin/ocean-porteiro.new /usr/local/bin/ocean-porteiro
install -m 644 ocean-porteiro.service /etc/systemd/system/
cd /; rm -r "$t"; systemctl daemon-reload; systemctl enable -q ocean-porteiro; systemctl restart ocean-porteiro; sleep 3; systemctl is-active ocean-porteiro'
