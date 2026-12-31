#!/usr/bin/env bash
# Instala ou atualiza o intermediário: ./instalar.sh root@maquina IP_PUBLICO caminho/do/iroh-relay
# Usa os certificados e a senha de ~/.config/ocean-engine/ca, que nunca entram no git.
set -euo pipefail
cd "$(dirname "$0")"
maquina=$1 ip=$2 programa=$3 k=~/.config/ocean-engine/ca
t=$(mktemp -d); trap 'rm -r "$t"' EXIT; chmod 700 "$t"
sed "s/ENDERECO/$ip/" relay.toml > "$t/relay.toml"
printf 'IROH_RELAY_ACCESS_TOKEN=%s\n' "$(cat $k/token)" > "$t/env"
cp ocean-relay.service $k/relay.crt $k/relay.key "$t/"; cp "$programa" "$t/iroh-relay"; strip "$t/iroh-relay"
tar -C "$t" -cz . | ssh "$maquina" 'set -e; t=$(mktemp -d); tar -xz -C "$t"; cd "$t"
install -d -m 700 /etc/ocean-relay
install -m 600 relay.toml env relay.crt relay.key /etc/ocean-relay/
chmod 755 /etc/ocean-relay; chmod 644 /etc/ocean-relay/relay.toml
install -m 755 iroh-relay /usr/local/bin/iroh-relay.new; mv /usr/local/bin/iroh-relay.new /usr/local/bin/iroh-relay
install -m 644 ocean-relay.service /etc/systemd/system/
cd /; rm -r "$t"; systemctl daemon-reload; systemctl enable -q ocean-relay; systemctl restart ocean-relay; sleep 2; systemctl is-active ocean-relay'
