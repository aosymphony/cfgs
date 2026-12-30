---
kind: operations
translated_from: {source: md/configuration.md, sha256: d79f44310ac3d2aa68f4b5fcc781044454f20f186e23b7a53343d524688c9d7a, lang: de}
---

# Konfiguration

## Die Schlüsselwerte jeder Familie — erklärt, geprüft und geändert nach denselben Regeln in der GUI und auf der Kommandozeile

*Leser: Betreiber, die einen Schlüsselwert ändern; Verantwortliche einer Familie, die ihre Schlüsselwerte hinzufügen*

**aomation GmbH**

*Anleitung*

*Begleitdokumente: [README](../../README.md) · Familie ao [configuration](../../../ao/docs/md/configuration.md) (die Rangfolge, für die Flotte) · guip [configs](../../../guip/docs/md/configs.md) §6 (das Fenster Configuration und `/api/v1/settings`) · wfen [configs](../../../wfen/docs/md/configs.md) · pkgm [configs](../../../pkgm/docs/md/configs.md)*

## 1. Was cfgs ist

Ein Schlüsselwert des Bestands liegt an einem von mehreren Orten — in den
GUI-Präferenzen eines Kontos, in der Konfiguration des GUI-Daemons einer Familie,
in einer Umgebungsdatei der Installation. cfgs gibt ihnen allen eine Beschreibung
und ein Kommando — im Browser und auf der Kommandozeile, mit einer ausführlichen
Hilfe; Konfigurationen steuern nicht nur die GUI:

- jede Familie deklariert ihre Schlüsselwerte in einem **Katalog**,
  `specs/configs/settings.yaml`, der mit der Familie installiert wird;
- die Bibliothek **cfgs-lib** besitzt das Katalogformat: Sie prüft einen
  Katalog, prüft einen Wert gegen seinen Schlüsselwert und liest und schreibt die
  Speicher;
- das Kommando **`aoex cfgs`** erklärt jeden Schlüsselwert, zeigt seinen Wert und
  ändert ihn dort, wo er liegt.

Die Routen `/api/v1/settings` des guip-Daemons führen denselben Code aus (das
Modul `settings` des Daemons baut auf cfgs-lib auf), daher sind sich Browser und
Kommandozeile nie über eine Regel uneinig.

## 2. Der Katalog

Eine Datei je Familie, `specs/configs/settings.yaml`. `install host` kopiert den
`specs/`-Baum einer Familie nach `$AO_HOME/<family>/specs/` (der Schritt `specs`),
daher reist der Katalog mit der Familie; `aoex cfgs` liest die installierten.

```yaml
family: wfen
settings:
  - key: wfen.engine.service-account      # <family>.<part>.<name>
    group: security                       # one of the fleet's sixteen groups (§7)
    scope: estate                         # user | instance | estate
    store: ao-env                         # where the value lives (§3)
    env: AO_WFEN_ENGINE_SERVICE_ACCOUNT          # the variable, for ao-env / env-file
    label: service account                # as a window shows it
    type: string                          # enum | int | bool | string | text | colour | path | count | map | url | secret-ref
    default: wfen
    help: >-
      The account a run no person started acts as — …
    examples:
      - { value: bs29, gives: "scheduled runs act as the person bs29" }
    applies: [next-command, "restart:ao-wfen.service"]
  - key: wfen.engine.mode
    group: engines
    scope: estate
    store: env-file
    file: config/wfen.env                 # relative to $AO_HOME
    env: AO_WFEN_ENGINE_MODE
    label: mode
    type: enum
    values:
      - { value: tiny, meaning: "the caps hold" }
      - { value: enterprise, meaning: "no caps" }
    default: tiny
    help: The mode of every aoex-wfen process.
    applies: [next-command, "restart:ao-wfen.service"]
```

| Feld | |
|---|---|
| `key` | `<family>.<part>.<name>` — die besitzende Familie zuerst; der Schlüssel ist der Name des Werts in jedem Speicher, daher wird er nie umbenannt |
| `group` | eine der **sechzehn Gruppen** der Flotte (§7.1) — genau eine; eine unbekannte Gruppe oder keine ist ein Katalogfehler (eine noch geschriebene `section` wird gelesen und muss deklariert sein) |
| `scope` | `user` (jedes Konto hat seinen eigenen Wert), `instance` (ein Wert für jeden Benutzer des GUI-Daemons einer Familie oder der GUI-Richtlinie des Bestands), `estate` (ein Wert für den Host) |
| `store` | wo der Wert liegt — §3 |
| `field` | der Name im Speicher, wo er vom letzten Teil des Schlüssels abweicht |
| `env`, `file` | die Variable (`ao-env`, `env-file`) und die Datei (`env-file`, relativ zu `$AO_HOME`); die Variable wird aus dem Schlüssel abgeleitet, wenn `env` fehlt — `<family>.<group>.<key>` → `AO_<FAMILY>_<GROUP>_<KEY>` (Großbuchstaben, `.` und `-` → `_`; die Familie `ao` ist selbst das Präfix: `ao.ceph.fs.name` → `AO_CEPH_FS_NAME`); ein geschriebenes `env` ist der abgeleitete Name, eine Flottenvariable, die das Parameterregister deklariert (`AO_WL`, `AO_WF`), oder ein Name, den das Register noch als ausstehend führt (op/ao `specs/params/envs.yaml`, check-params E13) |
| `env_legacy` | der frühere Name einer umbenannten Variable und das Release, ab dem er abgelehnt wird (`{name: REN_LISTEN, until: v1.2.0}`): bis dahin nimmt jeder Leser zuerst die Variable, danach den früheren Namen; `set key` und `reset key` schreiben die Variable und nehmen eine frühere Zeile heraus; `aoex cfgs migrate envs` benennt um, was ein Knoten noch hält |
| `env_retired` | der frühere Name, sobald sein Release gekommen ist (`{name: CTPL_LISTEN, until: v1.1.37}`, das hierher verschobene `env_legacy`): kein Leser nimmt ihn; `get key` lehnt einen Schlüsselwert ab, dessen Datei ihn noch enthält, und nennt die Variable; `set key` und `reset key` nehmen seine Zeile heraus; `aoex cfgs migrate envs` benennt ihn um, und die Installation führt das aus und stoppt eine Aktivierung, solange einer übrig ist |
| `parameter` | die Register-Id des Parameters, dessen Standard dieser Schlüsselwert ist (`workload`, `bench-cephfs-size`): ein Kommando ohne `--<id>` (oder die Kartenvariable `<ID>`) nimmt den Schlüsselwert; `help` nennt den Parameter (check-params E15: der Parameter existiert und liest diese Variable) |
| `type` | `enum` (mit `values`), `int` (mit `min`, `max`), `number` (jede endliche Zahl, mit `min`, `max`), `bool`, `string` (nicht leer), `text` (ein Text oder leer), `colour` (`#rrggbb`), `path`, `count` (eine Zahl oder `all`), `map` (Name → true/false), `url` (http(s) oder leer = aus), `secret-ref` (ein Secret per Verweis, nie das Secret: `env:NAME`, `file:/abs/path`, `vault:<connection>/<path>#<field>`, `credential:<name>`, `safe://<backend>/<path>#<field>` oder leer = keines; ein Klartextwert wird abgelehnt, ohne ihn zu wiederholen, und cfgs löst einen Verweis nie auf) |
| `default` | der Wert, wenn nichts gespeichert ist — selbst gegen den Typ geprüft |
| `help`, `examples` | der Hilfetext und Beispielwerte mit dem, was sie bewirken |
| `gui` | für einen Benutzer-Schlüsselwert: wo die GUI ihre Browser-Kopie hält |
| `applies` | wann eine Änderung zählt: `now`, `next-command`, `restart:<unit>` (beliebig viele); keines ist `now` |
| `nodes` | nur Speicher `estate-records`: der Wert darf je Knoten des Bestands abweichen (`set key … --node N` schreibt die Überschreibung dieses Knotens neben den bestandsweiten Wert) |
| `host_only` | ein Umgebungs-Schlüsselwert mit einem Wert für den Host: keine Familien- und keine Kontoebene (§7.2.1) |
| `accounts` | ein Umgebungs-Schlüsselwert, von dem ein Konto einen eigenen Wert über dem der Familie haben darf (§7.2.1) |
| `aliases` | die früheren Schlüssel eines umbenannten Schlüsselwerts, ein Release lang von `get key`, `set key`, `reset key`, `force key` und `help` angenommen (ein Hinweis nennt den neuen Schlüssel); der gespeicherte Wert zieht nicht um |

Der Katalog einer umbenannten Familie nennt ein Release lang nach der Umbenennung ihre früheren Namen neben `family:` (`formerly: [<old name>]`):

- ein Schlüssel unter einem früheren Namen (`<old name>.<part>.<name>`) antwortet als der heutige Schlüssel (`<family>.<part>.<name>`) in `get key`, `set key`, `reset key`, `force key` und `help`;
- der Katalog wird unter einem früheren Namen gefunden wie unter dem heutigen;
- ein früherer Schlüssel (`aliases`) darf mit einem früheren Namen beginnen.

Ist dieses Release vorbei, wandert der Name von `formerly` nach `retired` (`retired: [<old name>]`): Ein Schlüssel, ein Katalog oder ein `--family` mit diesem Namen wird abgelehnt, und die Ablehnung nennt den heutigen Namen.

Die Prüfung (cfgs-lib `check`, ausgeführt für jeden Katalog, den `aoex cfgs` liest) lehnt ab:

- einen Schlüssel außerhalb seiner Familie oder einen Schlüssel aus weniger als drei Teilen;
- einen Schlüsselwert ohne Gruppe oder mit einer, die nicht im Vokabular steht;
- einen Schlüssel doppelt;
- einen früheren Schlüssel (`aliases`) außerhalb seiner Familie und ihrer früheren Namen oder einen, der auch einen anderen Schlüsselwert benennt;
- einen früheren Namen (`formerly`, `retired`), der kein Familienname ist (Kleinbuchstaben und Ziffern), oder einen ausgemusterten, der noch gelesen wird;
- einen unbekannten Typ oder Geltungsbereich;
- einen Benutzer-Schlüsselwert außerhalb von `user-prefs` oder ohne seine Browser-Kopie;
- einen Bestands-Schlüsselwert außerhalb einer Umgebungsdatei oder der Datensätze des Bestands (und einen dort, der kein Bestands-Schlüsselwert ist);
- einen Datensatz-Schlüssel (`<family>.<part>.<name>.<field>` mit einem Platzhalter `<name>`) außerhalb der Datensätze des Bestands oder mit seinem Platzhalter an erster oder letzter Stelle;
- einen Schlüsselwert der Datensätze des Bestands ohne seine Datei und `nodes: true` außerhalb davon;
- einen Umgebungs-Schlüsselwert ohne seine Datei oder einen Datensatz-Schlüssel darin (er leitet keine Variable ab);
- eine frühere Variable (`env_legacy`, `env_retired`) an einem Schlüsselwert außerhalb einer Umgebungsdatei, gleich der Variable oder ohne ein Release `vX.Y.Z`;
- einen `parameter`, der keine Register-Id ist (das Flag wie getippt, ohne Bindestriche);
- ein `applies`, das sie nicht kennt;
- ein Enum ohne Werte;
- einen Schlüsselwert ohne Hilfe;
- einen Standard, der kein gültiger Wert ist.

Ein Katalog, der durchfällt, wird genannt und ausgelassen; die anderen bleiben bestehen.

## 3. Die Speicher

| Speicher | wo | wie cfgs ihn schreibt |
|---|---|---|
| `user-prefs` | `$AO_DATA/ao/guip-prefs/<account>.json` (0600, Verzeichnis 0700), eine Datei je Konto, geteilt von der GUI jeder Familie | über jeden laufenden GUI-Daemon |
| `guip-config` | `$AO_DATA/<family>/guip/config.json` | über den GUI-Daemon jeder Familie (`--family F`: nur den von F) |
| `guip-settings` | `$AO_DATA/<family>/guip/settings.json` | ebenso; der Daemon wendet ihn sofort an |
| `guip-auth` | `$AO_DATA/ao/guip-auth.toml`, die GUI-Autorisierungsrichtlinie des Bestands | über einen beliebigen GUI-Daemon |
| `ao-env` | eine Zeile `NAME=value` in `$AO_HOME/config/ao.env` | direkt |
| `env-file` | eine Zeile `NAME=value` in `$AO_HOME/<file>` (`config/wfen.env`) | direkt |
| — der Wert einer Familie für einen Umgebungs-Schlüsselwert | `$AO_DATA/<family>/cfgs/env.json` (§7.2.1) | direkt |
| `cfgs` | `$AO_DATA/<family>/cfgs/layer.json` — ein geschichteter Wert, den nur cfgs-lib liest (§7) | direkt |
| `estate-records` | `<estate store>/<file>` — eine YAML-Datei mit Datensätzen einer Familie im geteilten Dateisystem, das jeder Knoten einhängt (sonst `$AO_HOME/config/<file>`); eine Quelle für jeden Knoten (§3.1) | direkt |

### 3.1 Die Datensätze des Bestands

Eine Familie hält Datensätze, die jeder Knoten aus EINER Datei liest — die Regeln des Regelsatzes von moni (`moni.rules.<rule>.<field>`, moni docs/md/monitoring-rules.md):

- der Bestandsspeicher: `AO_ESTATE_STORE` (`none` = keiner), sonst der Speicher, in den der Knoten geschrieben wurde (`$AO_DATA/estm/estate-store`), sonst `$AO_DATA/cephfs/estate`, wo er vorhanden ist — die Regel des Bestandsinventars; ohne einen `$AO_HOME/config/<file>`;
- ein DATENSATZ-SCHLÜSSEL hat einen Platzhalter: `moni.rules.<rule>.interval-secs` ist der Schlüsselwert `interval-secs` jeder Regel — `aoex cfgs set key --key moni.rules.host.interval-secs --value 30` schreibt `rules: {host: {interval-secs: 30}}`;
- `--node N` (ein Schlüsselwert mit `nodes: true`) schreibt die Überschreibung dieses Knotens daneben: `rules: {host: {nodes: {N: {interval-secs: 30}}}}`;
- ein einfacher Schlüssel des Speichers ist ein Feld der obersten Ebene (`moni.ruleset.evaluator` → `evaluator:`);
- ein Zurücksetzen entfernt das Feld sowie den Datensatz und die Map, die es leer lässt — der eigene Wert der Familie gilt wieder;
- die Datei wird ganz geschrieben (eine temporäre Datei, die über sie umbenannt wird, 0644), jeder andere Datensatz bleibt erhalten, unter einem Kopf, der sagt, dass cfgs sie schreibt;
- ein Wert für den Bestand: keine Familienebene (`--family` wird abgelehnt), nie erzwungen;
- die GUI schreibt dasselbe (PUT `/api/v1/settings?node=N`, guip configs.md §6).

**Die Ebenen eines geschichteten Schlüsselwerts** (§7):

- `guip-config` hält den eigenen Wert einer Familie in ihrer `config.json` (der der Familie ao ist der globale; ein fehlendes Feld wird geerbt).
- `user-prefs` und `cfgs` halten den Wert einer Familie (und den globalen) in `$AO_DATA/<family>/cfgs/layer.json` (`values`).
- Die Datei der Familie ao hält auch, was erzwungen ist (`forced`, `forced_groups`).
- Der eigene Wert eines Kontos bleibt in seiner Präferenzdatei.
- Geschichtete Werte schreibt cfgs-lib direkt — `aoex cfgs` braucht dafür keinen laufenden Daemon, und eine offene GUI übernimmt die Änderung bei ihrem nächsten Lesen.

**Eine Umgebungsdatei** behält jede andere Zeile und jeden Kommentar:

- die erste aktive Zeile der Variable wird ersetzt, ein späteres Duplikat entfernt, eine fehlende angehängt;
- ein Zurücksetzen entfernt die Zeile, sodass wieder der Standard gilt;
- die frühere Zeile eines umbenannten Schlüsselwerts (`env_legacy`, `env_retired`) wird durch Setzen und Zurücksetzen herausgenommen — der Wert steht unter dem abgeleiteten Namen;
- die Datei wird ganz geschrieben (eine temporäre Datei, die über sie umbenannt wird), Modus 0644;
- ein Wert wird ohne Anführungszeichen geschrieben, in doppelten Anführungszeichen, wenn eine Shell ihn teilen würde;
- ein Wert mit einem doppelten Anführungszeichen, einem Backslash, einem `$`, einem Backtick oder einem Steuerzeichen wird abgelehnt — der Dispatcher `aoex` (der die `AO_*`-Zeilen von ao.env an jedes Kommando weitergibt), `EnvironmentFile` von systemd und eine Shell, die die Datei einliest, würden ihn jeweils anders auffassen.

**Ein eigenes Verzeichnis einer Familie** unter `config/` (`config/pkgm/` für
`pkgm.runs.wl-launch` in `config/pkgm/runs.env`) wird angelegt, wenn `$AO_HOME/config`
vorhanden ist; ohne es — keine Installation — wird das Schreiben abgelehnt.

**Ein Wert in der Prozessumgebung gewinnt** gegenüber `config/<family>.env`;
der Dispatcher lädt die `AO_*`-Zeilen von ao.env hinein. `set key` sagt das, wenn
die Shell die Variable schon trägt.

## 4. Das Kommando

```
aoex cfgs help [<family>|<group>|<family>.<group>|<key>]
aoex cfgs list keys [--catalogue-family F] [--family F] [--group G] [--scope user|instance|estate] [--for P] [--suite S] [--output json]
aoex cfgs get key --key <key> [--family F] [--account A] [--node N] [--for P] [--suite S] [--output json]
aoex cfgs set key --key <key> --value <value> [--family F | --account A | --node N]
aoex cfgs reset key --key <key> [--family F | --account A | --node N]
aoex cfgs reset key --group G [--family F]
aoex cfgs force key --key <key> | --group <group> [--clear true]
aoex cfgs export keys --file F [--catalogue-family F] [--group G]
aoex cfgs import keys --file F [--dry-run true]
aoex cfgs list versions [--key K] [--output json]
aoex cfgs rollback change --to N [--key K] [--dry-run true]
aoex cfgs watch changes [--after G] [--timeout-secs S] [--output json]
aoex cfgs rollout key --key K --value V --nodes A,B,… [--bake-secs S] [--health-command C] [--allow-warn true] [--dry-run true]
```

- **`help`** — ohne Thema: das Kommando, die Ebenen, die Geltungsbereiche, wer was
  ändern darf, wann eine Änderung zählt, die sechzehn Gruppen, dann die Schlüsselwerte
  jeder Familie nach Gruppe (Geltungsbereich, Werte, Standard). Mit einer Familie,
  einer Gruppe, der Gruppe einer Familie oder einem Schlüssel: dieser Teil vollständig —
  der Hilfetext, jeder Wert mit seiner Bedeutung, der Standard, Gruppe und
  Geltungsbereich, die Ebenen, wo er gespeichert ist, die Berechtigung, wann er zählt,
  die Beispiele als Kommandos und der aktuelle Wert. `help` liest nur die Kataloge und
  die Werte; es braucht keinen laufenden Daemon und schreibt nichts.
- **`list keys`** — die Schlüsselwerte NACH GRUPPE, in der Reihenfolge der Gruppen, mit
  dem geltenden Wert, dem Geltungsbereichs-Kennzeichen und der Quelle: ohne `--family`
  die globale Konfiguration (Familie ao: jeder Schlüsselwert), mit `--family F` die von F
  (die Schlüsselwerte ihres eigenen Katalogs, jeder geschichtete, die Schalter ihres
  GUI-Daemons). Eine Familie, die F ausführt und einen Wert hält, wird als Kandidat
  genannt (`; in a run
  of prot=zip`); `--for P` (Standard `AO_RUN_FAMILY`) löst auf wie
  in einem Lauf von P, `--suite S` (Standard `AO_RUN_SUITE`) wie in einem Aufruf über die Suite S.
- **`get key`** — ein Schlüsselwert für eine Familie (`get key --key <key> --family <family>`,
  ohne Familie der globale): `pkct: <key> = <value>   [<source>]`, dann jede
  Ebene — `global` (FORCED, wenn erzwungen), die laufende Familie, `own`, `account`,
  die Kandidaten — und was **reset to inherited** ergibt. Ein Schlüsselwert, der
  nicht geschichtet ist, meldet `one value, not inherited` und seine Quelle (`host`,
  die des Daemons, `default`).
- **`set key`**, **`reset key`** — der Wert wird zuerst gegen den Katalog geprüft;
  eine Ablehnung nennt den Schlüsselwert und was er sein darf. Ein **geschichteter**
  Schlüsselwert wird auf einer Ebene geschrieben: `--family F` der eigene Wert von F
  (`--family ao` der globale); ohne `--family` der Wert Ihres Kontos (bei einem
  Schlüsselwert je Konto) oder der globale. Ein Setzen unter einem erzwungenen globalen
  Wert wird abgelehnt, mit Nennung des Erzwingens. `reset key` entfernt den Wert dieser
  Ebene — die nächstschwächere gilt wieder (**reset to inherited**); `reset key --group G`
  tut das für jeden Schlüsselwert der Gruppe. Ein Schlüsselwert, der **nicht
  geschichtet** ist, wird dort geschrieben, wo er liegt (§3): ein Schalter eines
  GUI-Daemons über den Daemon (`--family F` nennt ihn), ein Umgebungs-Schlüsselwert in
  seiner Datei (der globale Wert; `--family F` schreibt den eigenen von F, §7.2.1),
  mit Nennung, wann die Änderung zählt und welcher Dienst neu zu starten ist.
- **`--account A`** — der eigene Wert des Kontos A für einen Schlüsselwert je Konto (nicht nur Ihres eigenen): `set key` und `reset key` schreiben und entfernen ihn, `get key` zeigt den für A geltenden Wert.
  - Er gilt für dieses Konto allein, in jeder Familie, über den Werten der Familien: Er wird mit `--family` abgelehnt, ebenso für einen Schlüsselwert, der einen Wert für alle Konten hat.
  - Ihr eigenes Konto braucht Ihre Sitzung, ein anderes Konto `configure` auf ao.
  - Ein anderes Konto muss existieren: Auf einem Bestand mit Konten wird usrm gefragt (`aoex usrm list local-accounts --output json`), und ein Konto, das es nicht nennt, wird abgelehnt — `--account A: no such account`; ebenso der Aufruf, wenn usrm keine Antwort gibt (es ist nicht installiert, oder die Sitzung darf die Konten nicht auflisten: `admin-users`). Dann wird nichts gelesen oder geschrieben.
  - `reset key --group G` nimmt kein `--account`: ein Schlüsselwert nach dem anderen.
  - `get key --output json` nennt, wer einen eigenen Wert hält: `families_own` (Familie, Wert) und mit `configure` auf ao `accounts_own` (Konto, Wert).
- **Für wen ein Wert gilt** — die beiden Spalten `families` und `accounts` der Tabelle Configuration, als Kommandos:
  - families `all`: `set key --key K --value V --family ao` (der globale Wert).
  - families `current` oder eine Liste: `set key --key K --value V --family F`, einmal je Familie.
  - accounts `all`: kein Wert eines Kontos — der Wert der Familie gilt für jedes Konto.
  - accounts `current`: `set key --key K --value V` (Ihr eigenes Konto, ein Schlüsselwert je Konto).
  - accounts eine Liste: `set key --key K --value V --account A`, einmal je Konto.
  - der Wert eines Kontos wird nicht je Familie gehalten: Bei anderen accounts als `all` sind die families `all`.
- **`--node N`** — ein Schlüsselwert der Datensätze des Bestands (§3.1), der je Knoten abweichen darf: `set key` und `reset key` schreiben und entfernen die Überschreibung dieses Knotens; `get key` zeigt den auf diesem Knoten geltenden Wert (seine Überschreibung, sonst den des Bestands).
- **`force key`** — erzwingt den globalen Wert eines geschichteten Schlüsselwerts oder
  jedes geschichteten Schlüsselwerts einer Gruppe über jeder Familie und jedem Konto;
  `--clear true` hebt das auf.

- **`export keys`** — die Konfiguration als Datei, die man in einen anderen Bestand mitnimmt (`kind: cfgs-keys`, `version: 1`, geschrieben mit 0600): jeder Wert, der auf der globalen, der Familien-, der Host-, der Datensatz- und der Knotenebene gespeichert ist, und jedes Erzwingen, für eine Katalogfamilie (`--catalogue-family`), eine Gruppe oder alle. Werte von Konten und die Schalter eines GUI-Daemons werden nicht mitgenommen; ein Secret steht nie darin (ein Secret wird als Verweis gespeichert, `secret-ref`).
- **`import keys`** — die Datei von `export keys`, in diesen Bestand übernommen. Jeder Eintrag wird zuerst gegen den Katalog dieses Bestands geprüft; einer, der nicht gültig ist, lässt die ganze Datei abweisen, mit Nennung jedes einzelnen (`entry N: …`), und nichts wird geschrieben. Ein bereits gleicher Wert wird übersprungen; der Rest wird Ebene für Ebene geschrieben, das Erzwingen zuletzt, jede Änderung im Audit mit `via import <file>`. `--dry-run true` listet, was sich ändern würde.
- **`list versions`** — die Versionen der Konfiguration: die Änderungen des Audits, ab 1 nummeriert. Versionen werden nur aus einer ungebrochenen Kette gelesen: Eine gebrochene Kette führt zur Ablehnung.
- **`rollback change --to N`** — die Werte so zurückgesetzt, wie sie bei Version N waren: für jeden nach N geänderten Schlüssel (mit `--key` nur einen) der Wert vor seiner ersten späteren Änderung, auf seiner Ebene. Das Erzwingen wird zuerst aufgehoben und zuletzt wieder gesetzt. Eine Änderung, die sich nicht zurücknehmen lässt — `migrate units`, `migrate envs`, der eigene Wert eines GUI-Daemons —, lässt den ganzen Rollback abweisen, nichts wird geschrieben. Jede Änderung steht im Audit mit `via rollback to N`; `--dry-run true` listet sie.
- **`watch changes`** — wartet auf die nächste Änderung eines Schlüsselwerts und nennt sie: die Generation, den Schlüssel, die Ebene, die Familie, die Aktion — nie den Wert. Jede Änderung über cfgs erhöht die Generation in `$AO_DATA/state/cfgs/changed.json` (inotify, kein Polling); ein Leser übergibt mit `--after` die letzte Generation, die er gesehen hat, daher geht zwischen zwei Aufrufen keine Änderung verloren. Steht `cfgs.changes.ntfr-event` auf true, wird eine Änderung, die sofort gilt, auch als ntfr-Ereignis `cfgs.key.changed` gesendet (Felder key, action, layer, family, account).
- **`rollout key`** — ein Schlüsselwert der Datensätze des Bestands, der je Knoten abweichen darf (`nodes: true`), Knoten für Knoten ausgerollt: Auf jedem Knoten von `--nodes` wird der Reihe nach seine Überschreibung gesetzt, die Wartezeit vergeht (`--bake-secs`, Standard 30), dann läuft die Gesundheitsprüfung — standardmäßig `aoex hlth status --scope ao --node true --url http://{node}:7899`, sonst `--health-command` oder `cfgs.rollout.health-command` (`{node}` wird ersetzt); Exit 0 besteht, Exit 1 (Warnung) besteht mit `--allow-warn true`. Eine nicht bestandene Prüfung setzt die erledigten Knoten in umgekehrter Reihenfolge zurück und hält an, mit Nennung des Knotens und der Ausgabe der Prüfung. Haben alle Knoten bestanden, wird der Wert des Bestands gesetzt, und die Überschreibungen werden entfernt. `--dry-run true` zeigt den Plan.

**cfgs startet nie etwas neu.** Für einen laufenden Dienst nennt das Kommando die
Unit (`restart ao-wfen.service`); der Betreiber startet sie neu.

Exit-Status:

- 0, wenn die Änderung überall vorgenommen wurde, wo sie verlangt war (eine Familie, deren Daemon nicht läuft, wird genannt und nicht als Fehler gezählt, solange einer sie übernommen hat);
- sonst 1 mit `aoex cfgs: <reason>`.

Woher die Kataloge kommen:

- die installierten Familien (`$AO_HOME/*/specs/configs/settings.yaml`);
- `--catalogue-root <dir>` (`AO_CFGS_CATALOGUE_ROOT`) liest stattdessen eine Flotte von Checkouts (`<dir>/ao-*/specs/configs/settings.yaml`) — ein Entwicklungs-Host;
- ist keine installiert, wird die Flotte gelesen, die die Installation festhält (`AO_FLEET_ROOT`).

### Beispiele, eines je Geltungsbereich

```
# user — your own GUI preference, every browser and every family's GUI
aoex cfgs set key --key guip.tables.max-length --value 30
aoex cfgs reset key --key guip.tables.max-length

# instance — one family's GUI for every user; without --family every family's
aoex cfgs set key --key guip.general.colour-mode --value slate
aoex cfgs set key --key guip.general.colour-mode --value forest --family pkgm
aoex cfgs get key --key guip.general.colour-mode

# estate — a line of an environment file; the service is named, not restarted
aoex cfgs set key --key wfen.engine.service-account --value bs29
#   wfen.engine.service-account = bs29   (AO_WFEN_ENGINE_SERVICE_ACCOUNT in /appl/ao/config/ao.env)
#     takes effect from the next command started; after a restart of ao-wfen.service
#     a running service reads it at its start — restart ao-wfen.service (cfgs never restarts a service)
aoex cfgs list keys --catalogue-family wfen --scope estate
```

## 5. Wer was ändern darf

Auf einem Bestand mit Konten (zuerst `aoex usrm login`):

| Schlüsselwert | braucht | geprüft von |
|---|---|---|
| der Wert Ihres Kontos für einen Benutzer-Schlüsselwert | Ihre Sitzung — jedes Konto ändert nur seinen eigenen | `aoex cfgs`, dem GUI-Daemon |
| ein globaler Wert (Familie ao), ein Erzwingen | `configure` auf `ao` | `aoex cfgs`, dem GUI-Daemon — die Rechtetabelle, je Objekt |
| der eigene Wert einer Familie | `configure` auf dieser Familie (`ao:<family>`) | ebenso |
| ein Schalter eines GUI-Daemons | die Berechtigung `configure` | dem GUI-Daemon (dieselbe Prüfung wie die eigene Route des Schlüsselwerts) |
| die GUI-Autorisierungsrichtlinie (`guip.general.auth-errors`) | `admin-users` | dem GUI-Daemon |
| ein Bestands-Schlüsselwert | die Berechtigung `configure` | `aoex cfgs`, gegen den Kontenspeicher und die Rollen des Bestands |
| ein Wert der Datensätze des Bestands (bestandsweit oder die Überschreibung eines Knotens) | `configure` auf `ao` | `aoex cfgs`, dem GUI-Daemon |

Ohne Konten (lokaler Modus) sind die eigenen Berechtigungen der Dateien das Gate; ein
Benutzer-Schlüsselwert gehört dem OS-Benutzer.

## 5.1 Das Audit jeder Änderung

- Jede Änderung über cfgs — `set key`, `reset key`, `reset key --group`, `force key`, `force key --clear true` und die von `import keys`, `rollback change` und `rollout key` — ist eine Zeile in `$AO_DATA/state/cfgs/audit.jsonl` (0600).
- Eine Zeile enthält die Zeit, das Konto (das der Sitzung, sonst den OS-Benutzer), die Aktion, den Schlüssel (oder die Gruppe), die Ebene (`global`, `family`, `account`, `host` für eine Umgebungsdatei, `daemon` für den Speicher eines GUI-Daemons, `estate` oder `node` für die Datensätze des Bestands — der Knoten im Feld der Familie), die Familie und die Werte vorher und nachher.
- Eine Änderung durch `import keys` oder `rollback change` nennt dies in `via` (`import <file>`, `rollback to N`); `list changes` zeigt es.
- Jede Zeile trägt den SHA-256 der Zeile davor: Eine entfernte oder bearbeitete Zeile bricht die Kette.
- `aoex cfgs list changes [--key K | --group G] [--since DATE] [--output json]` zeigt die Änderungen und prüft die Kette; eine gebrochene Kette wird mit Exit 1 gemeldet.

## 6. Die Schlüsselwerte einer Familie hinzufügen

1. Schreiben Sie `specs/configs/settings.yaml` im Repo der Familie (§2), jeden Schlüsselwert mit seiner `group` (§7.1). Nehmen Sie
   Bedeutung, Standard und Wertebereich aus der `docs/md/configs.md` der Familie
   — dieses Dokument bleibt die Referenz; der Katalog macht es änderbar.
2. Behalten Sie die `INSTALL_STEPS` der Familie mit `specs` bei (`specs/deploy/host/
   repo.conf`) — der Katalog wird mit dem specs-Baum installiert.
3. Prüfen Sie ihn: `aoex cfgs --catalogue-root <fleet> help <family>` liest den
   Checkout; ein Katalog, der die Prüfung nicht besteht, wird auf stderr genannt.
4. Ein eigener Speicher der Familie (eine Datei, die nur sie liest) darf in
   `store` genannt werden; cfgs zeigt einen solchen Schlüsselwert und lehnt es ab, ihn zu
   ändern — der Speicher kommt in die Liste von cfgs-lib, wenn cfgs ihn schreiben kann.

Die ausgelieferten Kataloge: mehr als 60, mit mehr als 1600 Schlüsselwerten, in 16 Gruppen.

- ao (die meisten: die Installations-Schlüsselwerte des Bestands, der Sollzustand des Ceph-Clusters (Gruppe ceph) und die `ao.gate.*` der Gates);
- bnch (die Parameter der Benchmarks, der Bench-Speicher und die benannten Varianten, Gruppe bench — `bnch.bench.*` in `config/bnch/bench.env`);
- guip (die der GUI), wfen und wlen (die der Engines);
- moni (die Überwachung, das SLA, die Datensatz-Schlüssel des Regelsatzes `moni.rules.<rule>.<field>`, `moni.nodes.<node>.<field>`, `moni.ruleset.evaluator`);
- pkgm, usrm (die Konten; ihre Schlüssel beginnen mit `user.`);
- prot (die Korrelation, der Speicher, der Scan und die Hinweise, die Schwellwerte und Varianten des Benchmarks prot);
- migr, obsv, prvd;
- acse (der Preiskatalog der Vertriebsunterstützung, Gruppe sales — `acse.*` in `config/acse/acse.env`; intern);
- jede andere Familie ihre `<family>.runs.wl-launch` und `wl-fast`;
- jeder Schlüsselwert nennt seine Gruppe; das Gate der Familie ao `gate/check-config-groups.py` prüft die der Flotte.

## 7. Globale und Familienkonfiguration

Es gibt eine globale Konfiguration in der Familie ao und eine spezifische in jeder
Familie. Eine Substrat-Konfiguration überschreibt eine Produkt- oder Suite-Konfiguration,
die wiederum die globale überschreibt; die globale kann je Konfigurationseintrag so
erzwungen werden, dass sie alle überschreibt. Die Konfigurationseinträge sind gruppiert.

### 7.1 Die Gruppen

EIN Vokabular für die Flotte, das hier liegt: `specs/configs/groups.yaml`, eingebettet
in cfgs-lib (`groups`). Jeder Schlüsselwert nennt genau eine; die Reihenfolge ist die
der Fenster des Fensters Configuration, von `list keys` und von `help`:

| Gruppe | enthält |
|---|---|
| engines | welche Workflow-, Workload-, Dokument- und GUI-Engine ein Kommando ausführt; die Modi der Engines |
| runs | Läufe und Planung — wl-launch (daemon · spawn), wl-fast, Queues und Arbeitslisten, Abfragen |
| resources | Worker, Pools, Threads, parallele Schritte, Obergrenzen, die Überlast-Schwellwerte, Timeouts |
| storage | Ketten-Wurzeln, Speicher und Zustandsverzeichnisse, Archivierer, Kompression, Containergröße, Kopien, Aufbewahrung von Datensätzen |
| ceph | der Ceph-Cluster des Bestands als Sollzustand: die Placement Groups der Pools, bulk und Autoscaler, das OSD-Speicherziel und Scheduler-Profil, der MDS-Cache (`ao.ceph.*`; verglichen und angewendet von `ceph-desired.py` in `scripts/nodes` der Familie bnch) |
| connections | Endpunkte, URLs, Ports, TLS, die Firewall, die Adressen von Collabora und docp, Verbindungsverzeichnisse |
| security | Zugriff, die Anmeldeoptionen, Autorisierungsfehler, Rollen, Dienstkonten, Schlüsselreferenzen |
| ai | die KI-Provider, ihre Schlüssel (per Referenz), die Provider-Manifeste |
| documents | die Dokument-Engine, die Dokumenttypen, die Übersetzungs-Engine, der Meldungskatalog |
| integration | Migration, der BPMN-Renderer, externe Systeme (SAP, andere Scheduler) |
| appearance | Firmenname und Akzentfarbe, Farbmodus, Rahmen, Schriften, Formulare, Workflow-Kästen, Anzeigemodi |
| tables | die Spaltenregel, die Standards für ↔ / ↕, die Kürzungsregel, die Zeilen für den Durchschnitt, die Längen |
| messages | Meldungsmodus, Datei und Zeilen, Traces, das Aktualisierungsintervall, Lineage-Ereignisse, die Überwachung des Bestands |
| gates | die Flotten-Gates: die Schwere jedes Gates (fail · warn · off), die Familien, die es zählt, seine Schwellwerte (`ao.gate.<name>.*`; Ausnahmen: `aoex sdlc gate waiver`) |
| bench | die Benchmarks: Schwellwerte, Knoten, Größen, Jobs, Dauern, die Füllung, der Watchdog, die ruhigen Knoten, die Benchmark-Sperre, der Bench-Speicher und die benannten Varianten (`<family>.bench.*`; die eigenen Parameter eines Laufs überschreiben sie) |
| sales | der Preiskatalog der Vertriebsunterstützung (intern): Listenpreise je Einheit und Edition, Editionsfaktoren, das Positionierungsband, Bündel-, Laufzeit- und Partnerrabatte, Appliance-, Support- und Kreditbedingungen — jedes Angebot wird daraus berechnet |

### 7.2 Die Ebenen

Ein **geschichteter** Schlüsselwert — Speicher `user-prefs`, `guip-config` oder `cfgs` — hat
einen Wert je Ebene. Für eine Familie (das ZIEL: die Familie, deren GUI ihn zeigt oder
deren Code ihn liest) ist der geltende Wert, vom schwächsten zum stärksten:

| | Ebene | wo |
|---|---|---|
| 1 | der Standard des Katalogs | der Katalog |
| 2 | **global** — der Wert der Familie ao | die Ebene von ao |
| 3 | **die Suite**, über die das Kommando gestartet wurde (`aoex <suite> …`, die GUI der Suite; `AO_RUN_SUITE`): die Standards, die sie allem gibt, was unter ihr läuft | die Ebene der Suite |
| 4 | **das laufende Produkt** — die Familie, deren Kommando läuft (`AO_RUN_FAMILY`, das wfen für jeden Lauf setzt), wenn ihre Installationshülle (Familie ao `specs/deploy/family-deps.yaml`, `require-all`) das Ziel enthält: der Standard, den sie den Substraten gibt, die sie ausführt | die Ebene dieser Familie |
| 5 | **own** — der eigene Wert des Ziels: der eigene Wert eines Substrats schlägt den des Produkts und den der Suite | die Ebene des Ziels |
| 6 | **account** — der eigene Wert eines Kontos, für einen Schlüsselwert je Konto (appearance, tables, messages) | die Präferenzen des Kontos |

und über allen ein **erzwungener globaler Wert**: Die Familie ao erzwingt einen
Schlüsselwert oder eine ganze Gruppe, und ihr Wert gilt für jede Familie und jedes
Konto; darunter ist der Eintrag schreibgeschützt („forced by global“), und ein Setzen
wird abgelehnt, mit Nennung der erzwingenden Ebene (`… forced by global (family ao, its group tables) — only the
global value counts; lifting it needs configure on ao`). Ein Zurücksetzen unter einem
Erzwingen ist erlaubt: Es entfernt einen Wert, der nicht zählt, solange das Erzwingen gilt.

**Die Suite eines Aufrufs** (`AO_RUN_SUITE`):

- Sie wird gesetzt, wenn ein Kommando über eine Suite gestartet wird, auf der Kommandozeile oder in der GUI der Suite. Ohne Suite ändert sich nichts.
- Die äußerste Suite zählt: Ruft eine Suite eine andere auf, gelten darunter weiter ihre eigenen Einstellungen.
- Sie gilt für die Produkte und Substrate des Aufrufs, in geschachtelten Workflows, für einen Lauf aus der Warteschlange, auf einem anderen Knoten und nach einem Fortsetzen. Der Datensatz des Laufs nennt sie (`suite`).
- Ein Kommando, ein Zeitplan oder ein Auslöser, der über eine Suite gespeichert wurde, behält sie in seinem Datensatz und läuft später mit denselben Einstellungen. Eine Änderung ohne Suite lässt sie, wie sie ist.
- Sie wählt nur Standards und ist nie ein Recht: Jeder kann eine Variable setzen. Ein Schlüsselwert, der etwas schützt (Rechte, Anmeldung, Geheimnisse, Gates, die Prüfspur), nimmt nie den Wert einer Suite, und ein erzwungener globaler Wert bleibt in Kraft.
- Ein Name, der keine Suite ist, oder eine nicht installierte Suite wird mit einer Warnung übergangen.
- User-Exits nehmen keine Suite: Eine Suite kann keinen Exit der Installation abschalten.

**Ein Substrat, das zwei Produkte ausführen**, nimmt den Wert desjenigen, dessen Kommando
läuft: pkct in einem Lauf von pkgm nimmt den Wert von pkgm, in einem Lauf von prot den
von prot. **Außerhalb eines Laufs** werden die Familien, die der Aufrufer sein könnten und
einen Wert halten, als **Kandidaten** gezeigt, und keiner wird genutzt — `get key --key <key> --family pkct` gibt `candidates  prot =
zip (in a run of that family; outside a run none is used)` aus. Die Aufruferebene ist
jede Familie, deren Hülle das Ziel enthält, gleich welcher Klasse (pkgm ist
`CLASS=substrate` in seiner repo.conf und gibt pkct trotzdem in einem Lauf von pkgm
seinen Wert); die globale Familie ao ist nie ein Aufrufer.

**Jeder Wert nennt seine Quelle**: `default` · `global` · `suite <family>` · `<family>` (die laufende)
· `own` · `account` · `forced` — und für einen nicht geschichteten Schlüsselwert
`host` (eine Umgebungsdatei), `estate`, das `own` des Daemons oder `start flag`.
**Reset to inherited** entfernt den Wert einer Ebene: den des Kontos (zurück zum Wert der
Familie), den eigenen einer Familie (zurück zu dem des laufenden Produkts, sonst dem
globalen, sonst dem Standard), den globalen (zurück zum Standard).

**Nicht geschichtet** — ein Wert, nicht geerbt, nie erzwungen:

- ein Umgebungs-Schlüsselwert mit einem Wert für den Host (§7.2.1);
- die Autorisierungsrichtlinie des Bestands (`guip-auth`);
- die laufenden Schalter eines GUI-Daemons (`guip-settings`: die Dokument-Engine).

#### 7.2.1 Die Ebenen eines Umgebungs-Schlüsselwerts

Ein Umgebungs-Schlüsselwert (Speicher `ao-env`, `env-file`) hat dieselben Ebenen in derselben Reihenfolge:

| | Ebene | wo |
|---|---|---|
| 1 | der Standard des Katalogs | der Katalog |
| 2 | **global** — die Zeile des Hosts | seine Umgebungsdatei, wie immer |
| 3 | **die Suite**, über die das Kommando gestartet wurde | `$AO_DATA/<suite>/cfgs/env.json` dieser Suite |
| 4 | **das laufende Produkt** | `$AO_DATA/<family>/cfgs/env.json` dieser Familie |
| 5 | **own** | `$AO_DATA/<family>/cfgs/env.json` der Zielfamilie |
| 6 | **account** — nur für einen Schlüsselwert mit `accounts: true` | `$AO_DATA/ao/cfgs/env-accounts/<account>.json` (0600) |

- `aoex cfgs set key --key <key> --value <value> --family F` schreibt den eigenen Wert von F; ohne `--family` oder mit `--family ao` wird die Zeile des Hosts geschrieben.
- `aoex cfgs force key --key <key> | --group <group>` lässt den Wert des Hosts über jeder Familie und jedem Konto gelten.
- Wo keine Familie und kein Konto einen Wert hält, ist der Wert die Zeile des Hosts, sonst der Standard; die Quelle ist dann `host` oder `default`.
- Der eigene Wert einer Familie braucht `configure` auf `ao`, wie die Zeile des Hosts: Diese Schlüsselwerte nennen Programme, Verzeichnisse und Adressen.

Wie ein Kommando ihn übernimmt:

- `aoex <family> …` setzt für das Kommando, das es startet, die Variablen, deren geltender Wert von einer Ebene über der Zeile des Hosts kommt.
- `AO_CFGS_LAYERED` nennt sie, damit ein verschachteltes `aoex` sie für seine eigene Familie erneut auflöst.
- Eine dem Aufruf übergebene Variable gewinnt gegenüber jeder Ebene, so wie sie gegenüber der Datei gewinnt.
- Eine Variable, die die Zeile des Hosts wiederholt, zählt als die Zeile des Hosts.
- Ein laufender Dienst behält den Wert des Hosts ab seinem Start; die Workflow-Engine fragt je Familie nach dem, was sie je Familie entscheidet (die Verarbeitungsperiode, wfen [schedule-algebra](../../../wfen/docs/md/schedule-algebra.md) §5).

Ein Wert für den Host, nie geschichtet und nie erzwungen:

- ein Schlüsselwert der Gruppe security, ceph oder gates;
- ein Schlüsselwert der Familie ao (die Installation selbst);
- ein Schlüsselwert, den nur ein Dienst bei seinem Start liest (`applies` nennt nichts außer `restart:<unit>`);
- ein Schlüsselwert, dessen Katalog `host_only: true` sagt.

### 7.3 Die Ansichten

**Die GUI der Familie ao zeigt die GLOBALE Konfiguration** — jeden Schlüsselwert jedes
installierten Katalogs (die des Hosts, des Bestands, der Konten und die Werte, die jede
Familie erbt); `aoex cfgs list keys` ohne `--family` ist dieselbe Ansicht.
**Die GUI jeder anderen Familie zeigt die Konfiguration dieser Familie** — die
Schlüsselwerte ihres eigenen Katalogs, jeden geschichteten Schlüsselwert und die Schalter
ihres Daemons, jeden Wert mit seiner Quelle; `aoex cfgs list keys --family F` ist dieselbe
Ansicht. GUI und Kommandozeile lösen mit demselben Code auf (cfgs-lib `layers`), daher
können sie nicht voneinander abweichen.

Das Fenster der GUI zeigt die Schlüsselwerte unter zwei Einträgen. Welcher es ist, wird
hier entschieden, durch `view_item` (cfgs-lib `layers`):

| Eintrag | enthält |
|---|---|
| common | in einer Familie: jeden geschichteten Schlüsselwert aus dem Katalog einer anderen Familie; in ao: jeden geschichteten Schlüsselwert |
| family | in einer Familie: ihren eigenen Katalog und was nicht geschichtet ist; in ao: was nicht geschichtet ist — ein Wert für den Host, den Bestand oder ao selbst |

- Eine Änderung unter *common* in Familie F ist der eigene Wert von F, wie `aoex cfgs set key --key <key> --value <value> --family F`; ihr Zurücksetzen ist `aoex cfgs reset key --key <key> --family F`.
- `keep_own` nennt für einen globalen Wert die Familien mit eigenem Wert: Eine Änderung des globalen Werts erreicht sie nicht; keine wird genannt, solange der Wert erzwungen ist.
- Ein Umgebungs-Schlüsselwert (Speicher `ao-env`, `env-file`) steht unter *family*; seine Ebenen sind die aus §7.2.1.
