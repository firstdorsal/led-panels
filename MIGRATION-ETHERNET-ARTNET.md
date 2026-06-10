# Umbau: RS-485 → Ethernet / Art-Net mit WLED

> Status: **Planung** · Letzte Aktualisierung: 2026-06-10
> Dieses Dokument beschreibt den kompletten Umbau der LED-Panels vom kaputten
> RS-485-Sender-Hub auf eine Ethernet-/Art-Net-Lösung mit WLED. Es ist als
> geteilte Arbeitsgrundlage fürs Team gedacht.

---

## 1. Ziel

- Panels in **~20 m Abstand** aufhängen, **ein einziges Kabel** pro Panel (Strom + Daten).
- Den **kaputten RS-485-Sender-Hub ersetzen** (nicht reparieren).
- Steuerung über **Art-Net** direkt aus **TouchDesigner** (Wunsch des TD-Manns).
- Möglichst viel **bestehende Hardware wiederverwenden**, Kosten gering halten.

## 2. Designentscheidungen (festgelegt)

| Thema | Entscheidung | Begründung |
|---|---|---|
| Protokoll | **Art-Net über Ethernet** (sACN/E1.31 als spätere Skalierung) | TD spricht es nativ, Standard, vollduplex |
| Controller/Panel | **ESP32 mit kabelgebundenem Ethernet** (RMII/LAN8720), **Stock-WLED** | fertige Firmware, kein Custom-Code |
| Strom | **„Hybrid-PoE":** bestehende **24 V** auf freien Cat-Paaren eingespeist, lokaler Buck am Panel | volle Helligkeit, billig, reuse der 24-V-Infra |
| Accelerometer/Tap | **entfällt** | vom Team nicht benötigt; Stock-WLED kann ADXL345 nicht |
| Kabel | **Cat5e/Cat6, Vollkupfer (kein CCA), 4-paarig, fertig konfektioniert** | Stromtragfähigkeit + keine Eigen-Crimpung |

## 3. Zielarchitektur

```
TouchDesigner ──Art-Net (UDP)──> [dummer Switch] ──Cat6 (≤20 m)──> Panel
                                       ↑                              │
                                 24V PSU 200W (vorhanden)             │ RJ45: Daten auf Paar 1/2 + 3/6
                                       │                              │ 24V auf freien Paaren 4/5 + 7/8
                                 Passiv-PoE-Injektor          ┌───────┴────────┐
                                 (+ Sicherung pro Strang)     │ Passiv-PoE-     │
                                                              │ Splitter        │
                                                              └──┬──────────┬───┘
                                                       Daten→ESP32   24V→XL4015→5V
                                                                       │
                                            ESP32 (3.3V) ─ 74HCT125 ─> WS281x (2 Ketten à 50)
```

## 4. Was bleibt, was fliegt

**Wiederverwenden (Kosten 0):**
- 24 V / 200 W Netzteil
- XL4015 DC-DC 24 V→5 V (einer pro Panel, auf bestehender Receiver-PCB)
- **74HCT125 Level-Shifter** (zwingend nötig: ESP32 macht nur 3,3 V GPIO, WS281x-Daten brauchen 5 V)
- 330 Ω Daten-Schutzwiderstände, 1000 µF LED-Puffer
- LED-Panels (100 WS281x, 2 Ketten à 50), Gehäuse

**Entfällt komplett:**
- Sender Hub (Pico + MAX485 + XL4015 + Verteilung)
- MAX485-Module, DE/RE-Steuerung, RS-485-Terminierung (120 Ω)
- RS-485-Binärprotokoll, `panels-client` (Rust), Pico-Firmware (`panel-receiver`)
- voraussichtlich `panels-td-bridge` (TD → Art-Net → WLED direkt)

**Neu pro Panel:** ein ESP32-Ethernet-Board (ersetzt Pico + MAX485) + ein Passiv-PoE-Splitter.

## 5. Bill of Materials (für 5 Panels)

### Wiederverwendet
| Komponente | Menge | Anmerkung |
|---|---|---|
| Netzteil 24 V / 200 W | 1 | reicht knapp für 5× Vollweiß → Helligkeit cappen (s. §8) |
| XL4015 DC-DC 24→5 V | 5 | auf vorhandener Receiver-PCB |
| 74HCT125 Level-Shifter | 5 | bleibt im Datenpfad |
| LED-Panel 10×10 (100 WS281x) | 5 | unverändert |

### Neu zu beschaffen (Preise recherchiert, Stand Juni 2026, EUR brutto ca.)

| Komponente | Konkretes Produkt / Spez | Menge | Stückpreis | Σ | Quelle |
|---|---|---|---|---|---|
| **ESP32-Ethernet-Board (Budget)** | **WT32-ETH01** (LAN8720; kein USB → USB-TTL zum Flashen) | 5 | **~7 €** | ~35 € | ei-ot.de / androegg.de |
| **ESP32-Ethernet-Board (Premium)** | **Olimex ESP32-POE-ISO** (onboard-USB, mehr GPIOs, robust) | 5 | **~28 €** | ~140 € | Mouser / DigiKey / The Pi Hut |
| Netzwerk-Switch | **TP-Link TL-SG108** 8-Port Gbit, lüfterlos, Metall | 1 | **~18–22 €** | ~20 € | Amazon.de / Reichelt |
| Passiv-PoE Injektor+Splitter | **DeLOCK Passive-PoE-Set** o. ä., 5,5/2,1 mm, bis 48 V | 5 | **~10 €** (Set) | ~30–50 € | Geizhals/Reichelt; günstiger als 5er-Kit ~15–25 € gesamt |
| Sicherung + Verteilung | **Offgridtec 12-Fach KFZ-Sicherungshalter** (Verteilung **und** Sicherung pro Strang in einem) | 1 | **~20 €** | ~20 € | Amazon.de / offgridtec.com |
| Flachsicherungen | **2–2,5 A**, 24 V | 5 | ~0,5 € | ~3 € | beliebig |
| **Patchkabel (Budget/Stage)** | **pro snake CAT6E 20 m** (flexibel, Neutrik-Stecker) | 5 | ~26 € | **~130 €** | Thomann |
| **Patchkabel (Premium)** | **Telegärtner CAT6A 20 m** (S/FTP, Vollkupfer) | 5 | ~50 € | ~250 € | Thomann |
| **Patchkabel (günstig fest)** | **FS.com Cat6 Patch 20 m** Vollkupfer | 5 | ~20 € | ~100 € | fs.com |
| Kleinteile | DC-Pigtails (5,5/2,1 mm), Schrumpfschlauch, Aderendhülsen | – | – | ~15 € | beliebig |

> ⚠️ Passiv-PoE-Set: **24-V-Tauglichkeit + Strombelastbarkeit (≥ 1,5 A)** vor Kauf prüfen — die meisten 5,5/2,1-mm-Sets können 48 V/2–3 A. Die teure **Olimex ESP32-POE-ISO-EA-IND**-Industrievariante (~59 €) **nicht** kaufen.

### Budget-Szenarien (5 Panels, **5× 20-m-Kabel**)

Gemeinsame Teile außer Boards & Kabel (Switch, 5× Passiv-PoE, Sicherung+Verteilung, Kleinteile) ≈ **~88 €**.

| Szenario | Boards | Kabel (5× 20 m) | **Gesamt neu** |
|---|---|---|---|
| **Sparsam** | WT32-ETH01 (~35 €) | pro snake (~130 €) | **~253 €** |
| **Empfohlen** | Olimex ESP32-POE-ISO (~140 €) | pro snake (~130 €) | **~358 €** |
| **Premium** | Olimex (~140 €) | Telegärtner (~250 €) | **~478 €** |

> **Sicheres Budget:** mit **~400–420 €** kalkulieren (Empfohlen-Szenario + ~15 % Puffer für Versand/Kleinteile/Ersatz). Reused-Teile (PSU, XL4015, 74HCT125, Panels) bleiben bei 0 €. TD-/Netzwerkseite braucht außer dem Switch keine zusätzliche Hardware.
> Wer schon brauchbare **Vollkupfer**-Strecken hat, drückt das Budget Richtung ~150–230 €.

## 6. Kabel-Spezifikation (Pflicht-Kriterien)

- ✅ **Vollkupfer / „bare copper" / OFC** — **niemals CCA** (Brand-/Widerstandsrisiko bei Stromeinspeisung)
- ✅ **4-paarig / 8-adrig**, RJ45 8P8C (kein 4-adriges Flachkabel — sonst keine freien Paare für 24 V)
- ✅ **23–24 AWG** ideal; Stage-Patch-Litze (~26 AWG) ist bei unseren niedrigen 24-V-Strömen ok (~4 V Abfall @ Peak über 20 m, Buck unkritisch)
- ✅ **Litze (flexibel)** für ständigen Auf-/Abbau; solid nur für feste Strecken
- ✅ Cat5e genügt (100 M); Cat6/6A ok, kein Muss
- Fertig konfektioniert kaufen (Thomann/Sommer Cable) **oder** Konfektions-Service (Kabelmeister.de, Konfektionskabel.de) — **nicht selbst crimpen**

Details/Quellen: siehe `README.md`-Notizen und Chat-Recherche.

## 7. Verdrahtung pro Panel

### LED-Ausgänge (ESP32 → bestehender 74HCT125 → LED-Ketten)
| WLED-Bus | ESP32-GPIO | über | Ziel | Physische LED-Indizes |
|---|---|---|---|---|
| Bus 0 | **IO4** | 74HCT125 (Eingang, den vorher Pico **GP17** nutzte) | J3 = **Kette 1** | 0–49 |
| Bus 1 | **IO14** | 74HCT125 (Eingang, den vorher Pico **GP16** nutzte) | J5 = **Kette 2** | 50–99 |

> Gilt für WT32-ETH01 **und** Olimex ESP32-POE-ISO (IO4 + IO14 sind auf beiden frei und keine Strapping-Pins).
> IO12/IO0/IO2/IO5/IO15 als LED-Ausgang **meiden** (Boot-Strapping).

### Stromversorgung des ESP32
- 5 V vom vorhandenen **XL4015** auf den **5V-Pin** des ESP32-Boards (gemeinsame 5-V-Schiene mit den LEDs).
- Onboard-3,3-V-Regler des Boards versorgt den ESP32-Kern.
- Die PoE-Funktion der Olimex-Platine wird **nicht** genutzt (wir speisen 24 V passiv ein und bucken lokal).

### Datenpfad
- Passiv-PoE-**Splitter** am Panel trennt 24 V (→ XL4015) von den Daten (→ RJ45 des ESP32).
- **Wichtig:** die 24 V **nicht** direkt in die RJ45-Buchse des ESP32 führen (Buchsen-Termination). Immer erst splitten.

## 8. Stromeinspeisung & Schutz (Quellseite)

- Pinout (Mode B, üblich): **+24 V auf Pin 4/5**, **GND auf Pin 7/8**. Vor Anschluss **Polarität mit Multimeter prüfen**.
- Pro Strang ein **Passiv-PoE-Injektor** (Switch-Port → Injektor → Kabel zum Panel), gespeist aus der 24-V-Verteilung.
- **Pro Strang eine Sicherung 2–2,5 A** in die 24-V-Leitung — schützt die dünnen Cat-Adern vor Kurzschluss am Panel.
- **Leistungsbudget:** 5 Panels × ~1,5 A (Vollweiß) ≈ 7,3 A @ 24 V ≈ 176 W → nah am 200-W-Limit.
  → In WLED **globale Helligkeit auf ~60–70 % cappen** (Reserve + augenfreundlicher). Realer Partybetrieb liegt deutlich darunter.

## 9. Netzwerk- & Universe-Plan

- Eigenes, isoliertes Subnetz, **keine DHCP nötig** (nur dummer Switch). Feste IPs.
- 100 LEDs = 300 DMX-Kanäle = **1 Universe pro Panel**.

| Panel | statische IP | Art-Net Universe |
|---|---|---|
| TD-Rechner (NIC) | 10.0.0.1 / 24 | – |
| Panel 1 | 10.0.0.101 | 0 |
| Panel 2 | 10.0.0.102 | 0 |
| Panel 3 | 10.0.0.103 | 0 |
| Panel 4 | 10.0.0.104 | 0 |
| Panel 5 | 10.0.0.105 | 0 |

> Variante: alle auf Broadcast mit Universe 0–4 — Unicast pro IP ist aber sauberer und lastärmer. NIC des TD-Rechners auf statische IP im selben Subnetz stellen.

## 10. WLED-Konfiguration (pro Panel)

1. **Flashen:** über [install.wled.me](https://install.wled.me) (Chrome/Edge, USB-Serial).
   - **Olimex:** onboard-USB nutzen.
   - **WT32-ETH01:** **kein** USB an Bord → USB-TTL-Adapter (3,3 V) an RX/TX, **IO0 beim Boot auf GND**.
2. **Ethernet:** *Config → WiFi Setup → Ethernet Type* = `Olimex ESP32-POE` bzw. `WT32-ETH01`. Statische IP setzen (s. §9).
3. **LED Preferences:**
   - Bus 0: Typ `WS281x`, Farbreihenfolge **RGB** (Firmware nutzt `NEO_RGB`), Start 0, Länge 50, GPIO **4**.
   - Bus 1: Typ `WS281x`, RGB, Start 50, Länge 50, GPIO **14**.
   - Gesamt 100 LEDs. Globale Helligkeit-Cap setzen (§8).
4. **2D-Konfiguration:** 1 Panel, **10×10**, horizontal, erster Pixel oben-links, **keine** Serpentine (Mapping macht die ledmap).
5. **ledmap:** Datei `ledmap-10x10.json` (siehe `wled/`) im Datei-Editor unter `http://<panel-ip>/edit` als **`ledmap.json`** hochladen, dann in den LED-Settings als Ledmap auswählen.
6. **Sync Interfaces:** Art-Net aktivieren, Start-Universe = 0, DMX-Mode **„Multi RGB"**, Realtime-Timeout (z. B. 2500 ms) setzen.

> **LED-Typ/Timing:** Firmware lief mit `NEO_KHZ800`. Falls Flackern auftritt → `CLAUDE.md`-Historie beachten (Ursache war seinerzeit der zu langsame MOSFET-Level-Shifter; mit 74HCT125 sollte 800 kHz sauber sein). Farbreihenfolge nach Test ggf. korrigieren.

## 11. Pixel-Mapping

Die `ledmap.json` bildet die logische 10×10-Matrix (zeilenweise, oben-links) auf die physische Verdrahtung ab. Sie ist 1:1 aus `LAYOUT_10x10` in `panel-receiver/src/main.cpp` erzeugt: `map[y*10 + x] = LAYOUT_10x10[y][x]`. Kette 1 = physisch 0–49, Kette 2 = 50–99.

**Primärweg (empfohlen):** TD sendet ein sauberes 10×10-Bild in zeilenweiser (x,y)-Reihenfolge (300 Kanäle), WLED remappt via `ledmap.json`.

**Fallback:** Sollte die WLED-Version die Ledmap bei Realtime-/Art-Net-Daten **nicht** anwenden (versionsabhängig), wird das Mapping **in TouchDesigner** gemacht (TD gibt die Pixel direkt in physischer Reihenfolge aus, WLED läuft als flacher 100-Pixel-Strip ohne Ledmap). → in Phase 2 mit dem Walk-Test verifizieren.

## 12. TouchDesigner-Setup

- `DMX Out` CHOP → Protokoll **Art-Net**, Ziel-IP = Panel-IP (Unicast), Universe = 0, 300 Kanäle (100× RGB).
- Pro Panel ein DMX-Out (oder ein Multi-Target-Setup). Pixel-Reihenfolge: zeilenweise (x,y) passend zur Ledmap.
- Framerate z. B. 30–44 fps (1 Universe ist bandbreitentechnisch unkritisch).

## 13. Schritt-für-Schritt Migration

> Konvention: `❌` offen · `✅` erledigt · Kommentare in der `Kommentar:`-Zeile.

### Phase 0 — Beschaffung
- ❌ BOM (§5) bestellen, Board-Variante final wählen (Olimex empfohlen)
- ❌ 5 fertige Vollkupfer-Patchkabel ordern
- Kommentar:

### Phase 1 — Einzel-Panel auf dem Tisch
- ❌ WLED auf 1 ESP32 flashen, Ethernet + statische IP konfigurieren
- ❌ ESP32 IO4/IO14 an bestehenden 74HCT125 → LED-Ketten verdrahten, 5 V vom XL4015
- ❌ Grundtest: Farbe füllen, beide Ketten leuchten
- Kommentar:

### Phase 2 — Mapping & Farbe
- ❌ `ledmap.json` hochladen, 2D 10×10 einrichten
- ❌ **Walk-Test** (Pixel (0,0)→(9,0)→…): läuft die Reihenfolge korrekt über das Panel?
- ❌ Farbreihenfolge prüfen (R/G/B-Test), ggf. korrigieren
- ❌ Falls Realtime-Ledmap nicht greift → Fallback Mapping in TD (§11)
- Kommentar:

### Phase 3 — Art-Net aus TouchDesigner (1 Panel, Netzwerk)
- ❌ Switch + statisches Subnetz, TD-NIC konfigurieren
- ❌ DMX-Out aus TD → Panel zeigt TD-Inhalt live
- Kommentar:

### Phase 4 — Power-Injection auf dem Tisch
- ❌ Injektor (24 V) + 20-m-Kabel + Splitter + Buck testen
- ❌ Spannung am Panel unter Vollweiß messen (> ~18 V?)
- ❌ Sicherung pro Strang einsetzen, Polarität verifizieren
- Kommentar:

### Phase 5 — Hardware-Integration pro Panel
- ❌ Pico + MAX485 von Receiver-PCB entfernen / abklemmen
- ❌ ESP32-Board montieren, an 74HCT125 + 5-V-Schiene + RJ45/Splitter
- ❌ Für alle 5 Panels wiederholen, IP/Universe je Panel setzen (§9)
- Kommentar:

### Phase 6 — Quellseite aufbauen
- ❌ 24-V-Verteilung ab PSU auf 5 Injektoren, je Sicherung
- ❌ Switch-Ports → Injektoren → Panel-Kabel beschriften
- Kommentar:

### Phase 7 — Volltest über 20 m
- ❌ Alle 5 Panels über echte 20-m-Strecken anschließen
- ❌ Dauertest Helligkeit/Spannung, Wärme an Kabeln/Injektoren prüfen
- ❌ Globalen Helligkeits-Cap final einstellen
- Kommentar:

### Phase 8 — TD-Mapping & Abnahme
- ❌ Alle Panels in TD gemappt, gemeinsame Show läuft synchron
- ❌ Abnahme-Checkliste (§14) durchgehen
- Kommentar:

### Phase 9 — Altlasten entfernen
- ❌ RS-485-Firmware/`panels-client`/`panels-td-bridge`-Status klären (archivieren statt löschen)
- ❌ `PROTOCOL.md`/`PROJECT.md` als „legacy" markieren oder aktualisieren
- ❌ Dieses Dokument finalisieren
- Kommentar:

## 14. Abnahme-Checkliste

- [ ] Jedes Panel per Ping erreichbar, feste IP
- [ ] Walk-Test je Panel korrekt (keine vertauschten Pixel)
- [ ] Farben korrekt (RGB-Reihenfolge stimmt)
- [ ] Live-Steuerung aus TD ruckelfrei über 20 m
- [ ] Spannung am Panel unter Last im grünen Bereich, keine heißen Kabel/Injektoren
- [ ] Sicherung pro Strang vorhanden und korrekt dimensioniert
- [ ] Helligkeits-Cap gesetzt, PSU-Last im Budget

## 15. Risiken & offene Punkte

- **Ledmap bei Realtime:** je nach WLED-Version greift die Ledmap evtl. nicht auf Art-Net-Daten → Fallback Mapping in TD (§11). **In Phase 2 verifizieren.**
- **WT32-ETH01:** schwacher Onboard-3,3-V-Regler + kein USB; bei der Budget-Variante sauberes 5 V einspeisen und USB-TTL zum Flashen bereithalten. Olimex umgeht beides.
- **PSU-Budget:** 200 W ist bei 5× Vollweiß knapp → Helligkeits-Cap ist Pflicht, nicht optional.
- **LED-Typ:** WS2811 vs. WS2812B ist in der Doku uneinheitlich; in WLED nach Test final festlegen.
- **CCA-Kabel:** unbedingt vermeiden — häufigster Billigkabel-Fallstrick.

## 16. Anhang

- `wled/ledmap-10x10.json` — fertige Ledmap (aus `LAYOUT_10x10` generiert).
- Quelle der Layout-Tabelle: `panel-receiver/src/main.cpp` (`LAYOUT_10x10`).
