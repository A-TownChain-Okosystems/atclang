# ATCLang Python-Bestand — historisches Archiv

> **ARCHIV / NICHT AUSFÜHRBAR / NICHT NORMATIV.** Diese AST-generierte
> Bestandsaufnahme beschreibt den Python-Bestand vom 2026-09-17 vor der
> Rückführung auf Rust-only. Sie ist keine aktuelle Quellcode- oder
> Verhaltensbeschreibung.

**Aktueller GitHub-Stand:** Auf `main` (HEAD
`d27766782cf9bad6f34c900c86c5002eea9212f7`) existieren weder
`src/atclang/` noch die damaligen Python-Test-Suiten. Die folgenden
Inventare bleiben ausschließlich als historische Git-Dokumentation erhalten.

## Verbindliche Architektur-Grenze

- **Rust is canonical:** `crates/atc-core` ist der produktive ATCLang-Kern und
  der einzige ausführbare VM-/Bytecode-Pfad dieses Repositories.
- **Python ist entfernt:** Die frühere Referenz-Pipeline und ihre Test-Suiten
  sind auf aktuellem `main` nicht vorhanden. Dieses Verzeichnis enthält nur
  eine historische Bestandsaufnahme.
- **Keine Rückmigration:** Aus diesem Inventar dürfen keine Python-Implementierungen
  rekonstruiert oder als Produktions-/Sicherheitsfunktionen übernommen werden.
- **Fail-closed:** Nicht implementierte Krypto-, Authentifizierungs- und
  Netzwerkoperationen dürfen keinen Erfolg simulieren. Produktionsfunktionen
  gehören in ihre kanonischen Rust-Komponenten und benötigen explizite Adapter.

## Paket-Uebersicht (src/atclang)

| Paket | Rolle |
|---|---|
| `abi/` | ABI-Definition (Call-/Callee-Views, Funktions-ABI) |
| `artifact/` | Artefakt-Handling (ATC-Artefakt-Format) |
| `cli/` | Kommandozeilen-Frontend |
| `compiler/` | Bytecode-Compiler (kontrollfluss, konstanten, ausdruecke, funktionen, klassen, ...) |
| `contracts/` | Contract-Utilities |
| `frontend/` | Lexer/Parser-Frontend (Tokenisierung, AST) |
| `host/` | Hostcalls (ATCHost) |
| `ir/` | Zwischendarstellung (IR) |
| `package/` | Paket-Handling |
| `profiles/` | Build-Profile |
| `runtime/` | Treiber-Laufzeit (driver_framework, event-Handling) |
| `security/` | Security-Gate (statische Analyse, fail-closed Verboets-Importe) |
| `semantics/` | Semantik-Analyse (Gate-Checks vor Codegen) |
| `stdlib/` | Standardbibliothek (collections, chain, crypto, io, math, net, strings, types, wallet) |
| `vm/` | Stack-VM (ATCStdlib-Hostcalls, ATCVM-Interpreter, OP-Opcode-Tabelle) |

## Verzeichnis

## src/atclang/ — Referenz-Implementierung (Pipeline)

*57 Dateien, 23003 Zeilen*

- [src/atclang/](src-atclang.md) — 57 Dateien, 23003 Zeilen

## tests/ — Test-Suiten

*6 Dateien, 1575 Zeilen*

- [tests/](tests.md) — 6 Dateien, 1575 Zeilen

## tools/ — Governance-Werkzeuge

*3 Dateien, 588 Zeilen*

- [tools/](tools.md) — 3 Dateien, 588 Zeilen

## Historische Funktionsnotizen — keine aktuelle API

Die folgenden Angaben stammen aus dem damaligen Python-Bestand und sind keine
Aussage über aktuell ausführbaren Code. Insbesondere sind die damaligen
ECDSA-/JWT-Simulationen und Netzwerk-Stubs **keine kryptografischen oder
Netzwerkimplementierungen** und dürfen nicht als solche verwendet werden.

Der aktuelle Rust-Kern wird separat im Quellcode und in CI geprüft:

- `crates/atc-core/src/vm.rs` führt verifizierte Programme mit checked
  Arithmetic und einem deterministischen Ausführungslimit aus.
- Der Produktionspfad akzeptiert ein `VerifiedArtifact`; der Rust-Kern enthält
  keine impliziten Host-, Uhr-, Zufalls- oder Netzwerkzugriffe.
- Echte Signatur-, Wallet-, Auth- und Netzwerkfunktionen bleiben Eigentum ihrer
  jeweiligen kanonischen Komponenten. Sie sind nicht durch diese Archivseiten
  implementiert oder freigegeben.
- Für aktuelle Semantik gelten ausschließlich die Rust-Quellen, normative
  Standards und deren SHA-gebundene CI-/Conformance-Evidenz.

## Repository-Status auf aktuellem main

Die Entfernung ist bereits im aktuellen Quellbaum vollzogen: Es gibt keine
ausführbaren `.py`-Dateien aus der früheren `src/atclang/`-Pipeline und keine
zugehörigen Python-Test-Suiten. Die vollständige Historie bleibt über Git
nachvollziehbar. Kanonisch verbleiben `crates/atc-core` (Rust) und die
Programm-/Conformance-Korpora. Dieses Archiv wird nicht als Ersatzquelle
verwendet.
