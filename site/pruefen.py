#!/usr/bin/env python3
"""Prüft die Seite flelink.run vor dem Ausrollen gegen das Repo. Schreibt nichts.

  python3 -I site/pruefen.py        aus der Wurzel des Repos; Exit 1 bei einer Abweichung

Regeln:
  version      `softwareVersion` im JSON-LD nennt die FLE-Version aus install.sh (FLE2_TAG), jedes „FLE Link X.Y.Z“ im
               Text die Version aus Cargo.toml
               (Ausnahme: Sätze, die sagen, womit eine Aufzeichnung gemacht wurde, „recorded … with FLE Link X.Y.Z“)
  platzhalter  kein {PLATZHALTER} im HTML
  csp          kein eingebettetes Skript, kein eingebetteter Stil, kein on…-Attribut (der Server erlaubt nur Dateien von sich)
  sitemap      jede Seite in sitemap.xml gibt es als Datei, und keine davon trägt noindex
  links        jede lokale Datei, auf die index.html zeigt (href, src, poster, data-cast, data-end), liegt in site/
               (install.sh und install.ps1 kommen beim Ausrollen aus der Wurzel dazu)
  aufnahmen    die Endzustände der Terminal-Aufzeichnungen in index.html passen zu den Dateien (casts_einsetzen.py --pruefen)
  unterseiten  site/models/ und site/gpu/ sind das, was site/seiten_bauen.mjs aus fit.js schreibt (nur wenn node da ist)
  passt-regel  die Regel der Seite (site/fit.js) besteht die Fälle aus den Rust-Tests (tests/site-fit.test.mjs; nur wenn
               node da ist, sonst ein Hinweis)
  hf-suche     die Suche bei Hugging Face (site/hf.js) besteht die Fälle aus hf.rs und die der Auswahl
               (tests/site-hf.test.mjs; nur wenn node da ist). Im Browser läuft sie nur, wenn der Server
               `connect-src 'self' https://huggingface.co` in seiner Content-Security-Policy schickt.

ausrollen.sh ruft dieses Skript vor dem rsync auf. Die Messzahlen der Seite hält im FYOS-Repo
site/gemeinsam/zahlen_pruefen.py gegen sirfyyn.de (eine Quelle für beide Seiten).
"""
from __future__ import annotations

import re
import shutil
import subprocess
import sys
from pathlib import Path

SITE = Path(__file__).resolve().parent
WURZEL = SITE.parent


def main() -> int:
    funde: list[str] = []
    cargo = (WURZEL / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'\[workspace\.package\][^\[]*?^version\s*=\s*"([^"]+)"', cargo, flags=re.S | re.M)
    if not m:
        print("Cargo.toml: keine Version unter [workspace.package] gefunden")
        return 1
    version = m.group(1)
    # Seit FLE 2.0 (20.12.2026) ist das Produkt der Seite FLE: softwareVersion nennt die FLE-Version, die install.sh
    # installiert (FLE2_TAG); „FLE Link X.Y.Z“ im Text bleibt die Version von FLE Link 0.1.x aus Cargo.toml.
    m2 = re.search(r'^FLE2_TAG="\$\{FLE2_TAG:-v([0-9][^}]*)\}"', (WURZEL / "install.sh").read_text(encoding="utf-8"), flags=re.M)
    if not m2:
        print("install.sh: kein FLE2_TAG gefunden")
        return 1
    fle_version = m2.group(1)
    for datei in sorted(SITE.glob("*.html")) + sorted(SITE.glob("models/*.html")) + sorted(SITE.glob("gpu/*.html")):
        roh = datei.read_text(encoding="utf-8")
        for v in re.findall(r'"softwareVersion"\s*:\s*"([^"]+)"', roh):
            if v != fle_version:
                funde.append(f"{datei.name}: version softwareVersion {v} statt {fle_version} (FLE2_TAG in install.sh)")
        # „recorded … with FLE Link 0.1.3“ und „with the recipe of FLE Link 0.1.21“ nennen die Version der Aufzeichnung
        # oder Messung, nicht die aktuelle; die bleibt stehen, bis neu gemessen ist
        ohne_herkunft = re.sub(
            r"(?:[Rr]ecorded[^.<]{0,80}with|[Rr]ecipe of) FLE Link v?\d+\.\d+\.\d+", "", roh
        )
        for v in re.findall(r"FLE Link v?(\d+\.\d+\.\d+)", ohne_herkunft):
            if v != version:
                funde.append(f"{datei.name}: version „FLE Link {v}“ statt {version}")
        for p in re.findall(r"\{[A-Z_0-9]+\}", roh):
            funde.append(f"{datei.name}: platzhalter {p}")
        # Der Server schickt Content-Security-Policy "script-src 'self'; style-src 'self'": eingebettete Skripte, Stile und
        # Ereignis-Attribute laufen dort nicht (lokal schon; am 10.11.2026 blieb so live das Raster ausgeblendet).
        for skript in re.findall(r"<script\b([^>]*)>", roh):
            if "src=" not in skript and "application/ld+json" not in skript:
                funde.append(f"{datei.name}: csp eingebettetes <script> ohne src (der Server führt es nicht aus)")
        if re.search(r"<style\b", roh) or re.search(r'\sstyle="', roh):
            funde.append(f"{datei.name}: csp eingebetteter Stil (<style> oder style=\"…\"; der Server wendet ihn nicht an)")
        if re.search(r'\son[a-z]+="', roh):
            funde.append(f"{datei.name}: csp Ereignis-Attribut (on…=\"…\"; der Server führt es nicht aus)")
    for loc in re.findall(r"<loc>https://flelink\.run/([^<]*)</loc>", (SITE / "sitemap.xml").read_text(encoding="utf-8")):
        ziel = SITE / (loc + "index.html" if loc == "" or loc.endswith("/") else loc)
        if not ziel.is_file():
            funde.append(f"sitemap.xml: sitemap /{loc} gibt es nicht")
        elif re.search(r'name="robots"[^>]*noindex', ziel.read_text(encoding="utf-8")):
            funde.append(f"sitemap.xml: sitemap /{loc} trägt noindex")
    index = (SITE / "index.html").read_text(encoding="utf-8")
    ziele = set(re.findall(r'(?:href|src|poster|data-end)="([^"#:?]+)(?:[?#][^"]*)?"', index))
    for mehrere in re.findall(r'data-cast="([^"]+)"', index):
        ziele.update(mehrere.split())
    for ziel in sorted(ziele):
        if ziel in ("./", "install.sh", "install.ps1"):
            continue
        if not (SITE / (ziel + "index.html" if ziel.endswith("/") else ziel)).is_file():
            funde.append(f"index.html: links {ziel} fehlt in site/")
    aufnahmen = subprocess.run([sys.executable, "-I", str(SITE / "casts_einsetzen.py"), "--pruefen"], capture_output=True, text=True)
    if aufnahmen.returncode != 0:
        funde.append("index.html: aufnahmen " + (aufnahmen.stdout.strip().splitlines() or ["passen nicht"])[-1])
    if shutil.which("node"):
        test = subprocess.run(["node", "--test", str(WURZEL / "tests" / "site-fit.test.mjs")], capture_output=True, text=True)
        if test.returncode != 0:
            funde.append("fit.js: passt-regel besteht tests/site-fit.test.mjs nicht (node --test tests/site-fit.test.mjs)")
        suche = subprocess.run(["node", "--test", str(WURZEL / "tests" / "site-hf.test.mjs")], capture_output=True, text=True)
        if suche.returncode != 0:
            funde.append("hf.js: hf-suche besteht tests/site-hf.test.mjs nicht (node --test tests/site-hf.test.mjs)")
        seiten = subprocess.run(["node", str(SITE / "seiten_bauen.mjs"), "--pruefen"], capture_output=True, text=True)
        if seiten.returncode != 0:
            funde.extend("unterseiten: " + z for z in (seiten.stdout.strip().splitlines() or ["seiten_bauen.mjs --pruefen schlug fehl"]))
    else:
        print("Hinweis: node fehlt, die Passt-Regel (tests/site-fit.test.mjs) wurde nicht geprüft.")
    for f in funde:
        print(f)
    print(f"FLE Link {version}: {len(funde)} Abweichungen.")
    return 1 if funde else 0


if __name__ == "__main__":
    sys.exit(main())
