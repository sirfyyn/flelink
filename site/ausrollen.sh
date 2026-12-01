#!/bin/bash
# flelink.run ausrollen: site/ plus die beiden Installer auf den VPS (nginx-Block: nur dort, /etc/nginx/sites-available/flelink.conf;
# er liegt in keinem Repo, Stand 01.12.2026).
# Aufruf aus der Wurzel des Repos:  bash site/ausrollen.sh            (Host: vps, sonst VPS=vps-notweg bash site/ausrollen.sh)
# Ohne --ja nur Trockenlauf (zeigt, was sich ändert).
set -euo pipefail
cd "$(dirname "$0")/.."
host="${VPS:-vps}"
# Erst prüfen: Version der Seite gegen Cargo.toml, Platzhalter, Sitemap, lokale Links. Bei einer Abweichung wird nichts ausgerollt.
python3 -I site/pruefen.py
stage="$(mktemp -d)"
trap 'rm -rf -- "$stage"' EXIT
rsync -a --exclude logo_gen.py --exclude pruefen.py --exclude casts_einsetzen.py --exclude seiten_bauen.mjs --exclude entwurf --exclude og.svg --exclude CNAME --exclude ausrollen.sh --exclude .DS_Store site/ "$stage/"
cp install.sh install.ps1 "$stage/"
if [ "${1:-}" != "--ja" ]; then
  rsync -a --delete --dry-run --itemize-changes --rsync-path="sudo rsync" "$stage/" "$host:/var/www/flelink/"
  echo "Trockenlauf. Ausrollen mit: bash site/ausrollen.sh --ja"
  exit 0
fi
ssh "$host" 'sudo cp -a /var/www/flelink /var/www/flelink.vor-$(date +%F-%H%M)'
rsync -a --delete --rsync-path="sudo rsync" "$stage/" "$host:/var/www/flelink/"
ssh "$host" 'sudo chown -R root:root /var/www/flelink'
for u in / /impressum.html /datenschutz.html /privacy.html /terms.html /sitemap.xml /llms.txt /models/ /models/deepseek-v4.1-flash.html /gpu/ /gpu/16gb.html /install.sh; do
  curl -s -o /dev/null -w "%{http_code} $u\n" "https://flelink.run$u"
done
# Die Modellsuche (site/hf.js) fragt huggingface.co aus dem Browser. Das geht nur, wenn die Content-Security-Policy des
# Servers es erlaubt; sonst blockiert der Browser, und die Seite meldet „Hugging Face could not be reached“.
if ! curl -s -D - -o /dev/null https://flelink.run/ | grep -i '^content-security-policy:' | grep -q "connect-src[^;]*https://huggingface.co"; then
  echo "ACHTUNG: Content-Security-Policy ohne connect-src https://huggingface.co – der Browser blockiert die Modellsuche."
fi
