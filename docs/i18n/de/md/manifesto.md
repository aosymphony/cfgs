---
kind: manifesto
area: common
translated_from: {source: md/manifesto.md, sha256: 3e6db7c5169872065255e6215542d02297e302a37ccb1b5a276aa94679ab2150, lang: de}
---

# Das Konfigurations-Manifest

*Jeder Schlüsselwert hat ein Zuhause.*

`cfgs` ist das Substrat, das den Katalog der Schlüsselwerte jeder installierten Familie liest, jeden Schlüsselwert erklärt, einen neuen Wert prüft, ihn dorthin schreibt, wo er liegt, und sagt, wann er wirkt. Es steht unter dem AO-Manifest und dem Substrat-Credo. Bei dieser Arbeit haben wir zu schätzen gelernt:

- **Einen deklarierten Schlüsselwert** mehr als einen entdeckten
- **Einen Satz Regeln** mehr als eine Regel je Bildschirm
- **Den wirksamen Wert, erklärt,** mehr als den Wert allein
- **Geprüft, bevor er geschrieben wird,** mehr als korrigiert, nachdem er etwas zerbrochen hat

## Thesen

- **1** Jeder Schlüsselwert liegt an einem Ort.
  - **1.1** Seine Familie deklariert ihn: was er tut, was er sein darf, seinen Standardwert, wo er gespeichert ist, wann er gilt.
- **2** Browser und Kommandozeile wenden dieselben Regeln an.
  - **2.1** Eine Bibliothek entscheidet; keine der beiden Oberflächen kann der anderen widersprechen.
- **3** Ein Wert wird geprüft, bevor er geschrieben wird.
  - **3.1** Ein Wert, der eine Familie zerbrechen würde, wird abgewiesen, mit dem Grund.
- **4** Jeder Wert sagt, woher er kommt.
  - **4.1** Konto, Familie, Bestand: Jede Ebene wird gezeigt, und welche gewonnen hat.
- **5** Ein Schlüsselwert sagt, wann er wirkt.
  - **5.1** Sofort oder nach dem Neustart eines benannten Dienstes. Nie „irgendwann“.
- **6** Wer einen Schlüsselwert ändern darf, entscheidet seine Berechtigung, nicht, wer die Datei erreichen kann.

## Maximen

1. *Einen Schlüsselwert, den niemand erklären kann, wagt niemand zu ändern.*
2. *Zwei Orte für einen Wert ergeben zwei Werte.*
