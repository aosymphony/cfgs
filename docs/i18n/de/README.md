---
translated_from: {source: ../README.md, sha256: 28ee0998502cb940cba68a16c792655c249ca2fbd8e8dd3c642b4e2a3daec1b0, lang: de}
---

# cfgs — Konfiguration

**Die Schlüssel-Werte jeder Familie, in der GUI oder auf der Kommandozeile geändert, nach denselben Regeln.**

- Jede Familie deklariert ihre Schlüssel-Werte in einem eigenen Katalog.
- `cfgs` liest die Kataloge der installierten Familien, erklärt jeden Schlüssel-Wert, prüft einen neuen Wert, schreibt ihn dorthin, wo er liegt, und sagt, wann er wirksam wird.
- Der guip-Daemon nutzt dieselbe Bibliothek; Browser und Kommandozeile sind sich daher bei keiner Regel uneins.
- Konfigurationen steuern nicht nur die GUI, daher ist die Konfiguration eine eigene Familie, `aoex cfgs`.

> **Substrat · gemeinsam** · Oberflächen: **CLI** (`aoex-cfgs`) + **Bibliothek** (`cfgs-lib`)

## Der Katalog

Jede Familie liefert `specs/configs/settings.yaml` aus; `install host` legt ihn neben die Familie. Ein Eintrag pro Schlüssel-Wert:

| Feld | |
|---|---|
| `key` | zuerst die Familie: `guip.tables.max-length`, `wfen.engine.service-account` |
| `group` | eine der sechzehn Gruppen der Flotte (`specs/configs/groups.yaml`: engines · runs · resources · storage · ceph · connections · security · ai · documents · integration · appearance · tables · messages · gates · bench · sales) |
| `scope` | `user` (jedes Konto sein eigener), `instance` (der Daemon einer Familie, jeder Benutzer), `estate` (der ganze Host) |
| `store` | wo der Wert liegt: `user-prefs` (`$AO_DATA/ao/guip-prefs/<user>.json`), die Datei eines Familien-Daemons, `ao-env` (`$AO_HOME/config/ao.env`), … |
| `type`, `values`, `default` | was gesetzt werden darf, jeder Wert mit seiner Bedeutung |
| `help` | was der Schlüssel-Wert tut, seine Wirkung, Beispiele |
| `applies` | sofort oder nach einem Neustart eines benannten Dienstes |

## Das Kommando

```
aoex cfgs help [<family>|<group>|<key>]     # every setting: group, scope, values, default, layers, permission
aoex cfgs list keys [--catalogue-family F] [--family F] [--group G] [--output json]   # by group; --family F: F's configuration
aoex cfgs get key --key <key> [--family F]              # the value, its source, every layer
aoex cfgs set key --key <key> --value <value> [--family F]    # F's own value (ao = global); without: your account / global
aoex cfgs set key --key moni.rules.host.interval-secs --value 30 [--node N]   # the estate's records: one source, a node's override
aoex cfgs reset key --key <key> [--family F]          # reset to inherited; reset key --group G
aoex cfgs force key --key <key> | --group <group> [--clear true]       # the global value over every family and account
```

**Globale und Familien-Konfiguration** (docs/md/configuration.md §7):

- ein geschichteter Schlüssel-Wert wird aufgelöst: global (Familie ao) < das Produkt, das die Familie ausführt < der eigene Wert der Familie < das Konto;
- ein erzwungener globaler Wert gilt über allem.

Die Regeln des Kommandos:

- `help` liest nur die Kataloge und funktioniert daher ohne laufenden Daemon.
- Ein Benutzer-Schlüssel-Wert braucht eine Sitzung; ein Instanz-Schlüssel-Wert die Berechtigung `configure` der Familie; ein Bestands-Schlüssel-Wert einen Administrator.
- Ein Schlüssel-Wert, der in `ao.env` liegt, wird dort geschrieben, und das Kommando nennt den neu zu startenden Dienst — der Neustart bleibt beim Betreiber.

## Stand

Die Anleitung ist [docs/md/configuration.md](docs/md/configuration.md).

**Gebaut:**

- die Bibliothek `cfgs-lib`: das Katalogformat, seine Prüfung, die Wertvalidierung, die Speicher, der Scope `estate`, der Speicher `env-file` und die Datensätze des Bestands, die Typen und `applies`;
- das Kommando `aoex cfgs`: help, list, get, set, reset und force; Export und Import, die Versionen und ihr Rollback, die Beobachtung und der Rollout Knoten für Knoten;
- die Kataloge jeder Familie, die `specs/configs/settings.yaml` ausliefert (§6 der Anleitung);
- das Modul `settings` des guip-Daemons läuft auf `cfgs-lib` (eine Git-Abhängigkeit auf ihren Kohorten-Tag).

## Diagramme

- Jedes Bild unten wird von `aoex diag` aus einer Quelle erzeugt, die AO hält — nie von Hand gezeichnet; `aoex diag export --docs` auf dieser Seite zeichnet sie neu, und die Flotten-Gate-Prüfung check-doc-diagrams schlägt bei einem veralteten Bild fehl.
- Die Begriffe: Ein DAG (gerichteter azyklischer Graph) hat Pfeile in eine Richtung und keinen Pfad, der zurückkommt — eine Karte, eine Build-Reihenfolge, eine Kette; ein DG (gerichteter Graph) darf einen haben — die Bedarfe der Familien, ein Netzwerk, ein Zustandsautomat.

- Als UML-Komponente: was sie nutzt, wer sie nutzt, die Daemons, die sie ausliefert.

<!-- diag:view uml_component_cfgs -->
![UML: cfgs — Komponenten](docs/diagrams/types/uml_component_cfgs.svg)
