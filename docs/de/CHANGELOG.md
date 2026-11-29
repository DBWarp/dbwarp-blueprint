# Änderungsprotokoll

> **Hinweis zur Übersetzung:** Dies ist eine maschinell unterstützte Übersetzung, die noch einer muttersprachlichen technischen Prüfung bedarf. Die [kanonische englische Fassung](../../CHANGELOG.md) ist maßgeblich und diese Übersetzung ist nicht als Vertragsgrundlage geeignet.

**Sprachen:** [English](../../CHANGELOG.md) | **Deutsch** | [Français](../fr/CHANGELOG.md) | [Español](../es/CHANGELOG.md) | [Polski](../pl/CHANGELOG.md) | [日本語](../ja/CHANGELOG.md) | [中文](../zh/CHANGELOG.md)

Release-Versionen bezeichnen den Collector. Die Blueprint-Schemaversion und
die Kodierung der Komprimierungsstichproben sind getrennte
Kompatibilitätsverträge; siehe [FORMAT.md](FORMAT.md) und
[Komprimierungsmessung](COMPRESSION_MEASUREMENT.md).

## 1.6.1

### Erfassung und Korrekturen für den Betrieb

- Die Generierung der Präsentation prüft, ob der Pfad PowerPoint sich von dem Eingabe- oder Ausgabepfad Blueprint unterscheidet, bevor eine der beiden Dateien geschrieben wird.
- MySQL und SQL Server Fallback-Erfassungen geben `len_avg = 0` für nicht gemessene Längen aus. Deklarierte Spaltenbreiten erscheinen nicht mehr als beobachtete Durchschnittswerte.
- Die PostgreSQL-Skripte zur Rechtevergabe beenden sich mit einem Fehler, wenn das Passwort des Collectors leer ist oder noch auf den Platzhalter eingestellt ist.
- Das Entfernen der PostgreSQL-Berechtigungen ist standardmäßig auf den gleichen Schema-Bereich wie die Bereitstellung eingestellt. Für einen ausgewählten Bereich, kopieren Sie die kommagetrennte Liste der Schemata für jede Ebene in das Widerrufs-Skript. Zusätzliche Berechtigungen wie UPDATE blockieren das Entfernen und rollen die Transaktion zurück.
- Builds, die aus entpackten Quellarchiven erstellt wurden, melden die ursprüngliche Revision und einen unbekannten Zustand des Working-Tree.
- Die Protokolldatei speichert die angegebene Compiler-Version oder `rustc-unspecified`, wenn der Build keine Version bereitgestellt hat.

### Aus der Quelle erstellen

- Erstellen Sie Release-Binärdateien mit Rust 1.99.1 und protokollieren Sie den genauen Compiler in den Herkunftsangaben des Releases. Normale Quellcode-Builds akzeptieren einen installierten Compiler ab der in `Cargo.toml` angegebenen Mindestversion, ohne den Release-Compiler herunterzuladen.

### PostgreSQL-Typnachweise

- Korrigieren Sie den portablen Wert `type` für PostgreSQL-Spalten mit `timestamp(n) with time zone` von `timestamp` zu `timestamptz`, passend zur bestehenden Zuordnung für einfache `timestamptz`-Deklarationen. Vergleiche mit Blueprints aus Version 1.6.0 zeigen diese Typänderung.
- Halten Sie selbst definierte PostgreSQL-Typnamen privat, auch wenn ein Typ in `pg_catalog` erstellt wurde; native Deklarationen erfordern einen Nachweis, dass es sich um einen integrierten Typ handelt.
- Behalten Sie die für den Sanitizer sicheren PostgreSQL-Katalogdeklarationen für die eingebauten Basistypen, Bereichstypen und Multibereichstypen bei, sowie für die genehmigten `citext`, `vector`, `halfvec`, `sparsevec`, `hstore`, `geometry` und `geography` Erweiterungstypen. Schemapräfixe werden entfernt, bevor die Deklaration geschrieben wird. Kanonische Deklarationen, die Anführungszeichen für Bezeichner enthalten, einschließlich des eingebauten `"char"` von PostgreSQL, bleiben weiterhin ausgeblendet.
- Halten Sie am Standort definierte Domänen, Enums, Composites, andere Erweiterungen und andere benutzerdefinierte Typnamen aus dem Blueprint heraus. Wenn die optionale Typ-Ursprungsabfrage nicht abgeschlossen werden kann, werden die betroffenen neuen Deklarationen weggelassen, ohne dass das Tabellen- oder Spalteninventar zurückgezogen wird. Eine nicht lesbare optionale Zeile lässt nur die Fakten dieser Zeile weg und behält andere lesbare Fakten bei. Der obligatorische Spaltenkatalog stellt weiterhin vordefinierte Zeit- und Zeitstempeldeklarationen bereit.
- Fügen Sie PostgreSQL Zeit- und Zeitstempeldeklarationen hinzu, wobei die
  deklarierte Genauigkeit und die Zeitzoneninformationen beibehalten werden,
  ohne jedoch die Quell-IDs zu übernehmen.
- Erfassen Sie strukturelle PostgreSQL-Spaltenfakten: `type_kind` für Array-,
  Domain-, Composite-, Range- und Enum-Spalten, `member_count` für die exakte
  Anzahl der Enum-Elemente sowie `domain_has_check`, das von Basis-Domains geerbte
  CHECK-Constraints einschließt. Typnamen und Enum-Bezeichnungen werden nie
  geschrieben. Kann diese optionale Abfrage nicht abgeschlossen werden,
  werden nur diese Fakten ausgelassen.

### Sicherheit und Abhängigkeiten

- Diese Version aktualisiert die Abhängigkeiten für Arrow, Parquet, TLS, die asynchrone Laufzeit und die Komprimierung auf aktuelle kompatible Versionen, einschließlich der zugehörigen Drittanbieterhinweise und Lizenzdateien. Die gepflegte PEM-Unterstützung in `rustls-pki-types` ersetzt die nicht mehr gepflegte Abhängigkeit `rustls-pemfile`; die Prüfungen enthalten nur dokumentierte
  Ausnahmen für Abhängigkeiten, für die es keine gepatchte Version gibt.
- MySQL `verify-ca` klassifiziert rustls-Fehler bei Zertifikatsnamen anhand
  ihres typisierten Fehlers. Der Modus prüft die bereitgestellte CA-Kette,
  ohne einen übereinstimmenden Hostnamen zu verlangen; alle anderen
  Zertifikatfehler bleiben fatal.

- Akzeptieren Sie SQL Server CA-Dateien, die ein PEM-Zertifikatsbündel oder ein einzelnes DER-Zertifikat enthalten. Ein führendes UTF-8-Byte-Order-Mark wird für Dateien ignoriert, die von älteren Windows PowerShell-Versionen geschrieben wurden.
- Blueprint akzeptiert jetzt auch für PostgreSQL und MySQL CA-Dateien mit führender UTF-8-Byteordnungsmarke, wie bisher schon für SQL Server.

### Gemeinsamer Blueprint-Kern

- Die gemeinsame Blueprint-Kernbibliothek, die Blueprint-Dateien liest und
  validiert, wurde intern korrigiert. Die Blueprint-Ausgabe von CLI wurde
  dadurch nicht verändert.

### Oracle Vorschau-Erfassungspaket

- Die Oracle Basic DBA Erfassungsskripte wurden in dieser Version geändert, sodass sich ihr erfasster Skript-Hash geändert hat. Verwenden Sie das Erfassungspaket, das mit 1.6.1 ausgeliefert wurde. Ein mit einem älteren Paket erfasstes Spool wird mit `DBP1505E` abgelehnt und muss erneut erfasst werden.

### Präsentation

- Aktualisieren Sie die Titelfolie mit dem DBWarp Blueprint-Logo, dem
  Blueprint Sky-Akzent und dem DBWarp-Logo unten rechts. Die anderen Folien
  behalten die bestehende Farbpalette des Unternehmens.
- Platzieren Sie das DBWarp Blueprint-Logo in der Fußzeile jeder Inhaltsfolie,
  in derselben Größe wie die bisherige Wortmarke.

### Terminal

- Das Terminal-Logo ist jetzt das DBWarp Blueprint-Logo und wird anhand der
  Breite ausgewählt: ab 90 Spalten in einer Zeile, ab 48 Spalten mit DBWarp
  über Blueprint und in schmaleren Terminals als Klartext. Die Breite wird
  unter Windows sowie unter Linux und macOS von der Konsole gelesen.
- `--help` und `--version` zeigen das Logo nur an, wenn ihre Ausgabe an ein
  Terminal geht. Umgeleitete oder erfasste Ausgaben enthalten daher nur Text.
  `--banner` zeigt das Logo immer an.
- Die abgetasteten `half`-, `blocks`- und `braille`-Darstellungen des
  DBWarp-Logos sind außer Betrieb. `--banner-mode` akzeptiert diese Werte
  weiterhin; jeder Wert zeigt das DBWarp Blueprint-Logo an.

### SQL Server-Quellumgebung

- Fordern Sie die optionalen SQL-Server-Nachweise zur Betriebssystemkapazität
  für jeden Artefaktdetailmodus außer `none` an: `summary`,
  `graph` und `analyzed`. Mit `--artifact-detail none` wird keine Kapazität
  angefordert. Ein nicht verfügbares DMV beeinträchtigt weiterhin nur die
  Zusatzinformationen zur Quellumgebung.

### Formulierungen für Bediener und Präsentationen

- Verwenden Sie für Oracle-Vorschaufehler stabile, identifikatorfreie
  Begründungs-Token anstelle implementierungsspezifischer Diagnosenamen.
  Vereinfachen Sie Oracle-Warnungen, CLI-Hilfetexte, Präsentationsmetadaten
  und die Folie zur Vertrauenswürdigkeit, sodass sie das für Bediener
  sichtbare Verhalten statt interner Implementierungstypen oder -methoden
  beschreiben.


- Behalten Sie einen abgeschlossenen Blueprint bei, wenn das optionale
  PowerPoint-Deck nicht geschrieben werden kann. Der Befehl meldet `DBP1506W`
  und wird erfolgreich beendet.
- Geben Sie `DBP1431W` aus, wenn erforderliche Katalogdaten dazu führen, dass
  ein oder mehrere ausgewählte Oracle-Eigentümer ausgelassen werden, während
  alle lesbaren Eigentümer erhalten bleiben.

## 1.6.0

### Blueprint-Schema v7

- Gibt Schema v7 mit ausdrücklicher Tabellenklassifizierung,
  Speicherorganisation, Partitionierung, Segmentzustand, Spaltenordnungen
  sowie reichhaltigeren Typ-, NULL-, generierten Wert- und Identitätssemantiken
  aus.
- Fügt je Tabelle und für die gesamte Erfassung Nachweise zu Struktur,
  Zeilenzahlen, zugeordneten Bytes, Statistiken und Beobachtungen der
  Quellumgebung hinzu. Fehlende, verweigerte, fehlerhafte oder durch die
  Auswahl begrenzte Nachweise bleiben ausdrücklich sichtbar, statt als
  gemessene Null oder vollständiges Inventar dargestellt zu werden.
- Fügt dem Artefaktinventar kataloggestützte Anforderungszustände je Objekt und
  begrenzte Komplexitätsnachweise hinzu. Die Gesamtvollständigkeit bleibt
  falsch, wenn ein erforderlicher Katalog oder die gewählte Prüfpopulation
  nicht nachweislich vollständig ist.
- Beibehalten der Kompatibilität mit den Eingabeformaten schema-v1 bis schema-v6. Ältere Versionen können möglicherweise keine Dateien im Format schema-v7 lesen.
### Erfassungstreue und Sicherheit

- Hält vollständige begrenzte Lesevorgänge, Teilstichproben und
  Katalogschätzungen für PostgreSQL, MySQL und SQL Server auseinander,
  einschließlich Zeilensicherheit, Vererbungsgrenzen, adaptiver MySQL-
  Bereichsfenster und speicheroptimierter SQL-Server-Tabellen.
- Verschärft die Konsistenz von Kardinalität, NULL-Anzahlen, Partitionen,
  Beziehungen und Aggregaten, damit gerundete oder unvollständige Nachweise
  nicht zu exakten Aussagen werden.
- Meldet die Abdeckung externer SQL-Server-Tabellen als ausdrückliche
  Einschränkung, wenn PolyBase nicht installiert ist.
- Begrenzt die Erfassung nach Zeilen, Bytes, Werten und Fristen. Nicht fatale
  Herabstufungen bleiben im Blueprint und Audit mit stabilen Meldungscodes
  sichtbar.

### Oracle-Geltungsbereich

- Diese Version fügt die Katalogerfassung für Oracle Basic für Oracle 12c, 19c,
  21c und 23ai/26ai als Vorschau hinzu: Die Erfassung erfolgt nur für den
  Katalog, wobei keine Tabellenzeilen gelesen werden und eine Bestätigung
  erforderlich ist. Weitere Informationen zu den Einschränkungen finden Sie
  unter `sql/grants/ORACLE_PREVIEW.md`.

### Release-Artefakte und Authentifizierung

- Linux-Release-Archive enthalten die Kerberos/GSSAPI-Authentifizierung für SQL
  Server. Sie laden die Kerberos-Laufzeitbibliothek der Plattform erst, wenn
  integrierte Authentifizierung ausgewählt wird. Der Collector startet daher
  ohne Kerberos-Bibliotheken; eine fehlende Laufzeit wird nur bei integrierter
  Authentifizierung mit `DBP1604E` gemeldet. Windows-Release-Binärdateien
  enthalten weiterhin die SQL-Server-SSPI-Authentifizierung.
- Beide integrierten Verfahren verwenden die Anmeldeinformationen des
  Betriebssystems und verweigern die Verbindung, wenn der Serverprinzipal nicht
  dem erwarteten entspricht.

### Betrieb und Kompatibilität

- Die Enhanced-Berechtigungsskripte für SQL Server fügen in einem separaten
  Batch eine Berechtigung auf Serverebene hinzu: `VIEW SERVER STATE` für SQL
  Server 2019 und `VIEW SERVER PERFORMANCE STATE` für 2022 und 2025. Damit kann
  eine Enhanced-Erfassung mit `--artifact-detail graph` oder `analyzed` grobe
  CPU- und Speicherbereiche für einen selbstverwalteten Server melden. Basic
  und Standard gewähren diese Berechtigung nicht und melden diese Bereiche als
  unbekannt; ein DBA kann den Batch entfernen, um Enhanced ohne sie
  beizubehalten.
- Aktualisiert den Abhängigkeitsstapel für SQL Server, PostgreSQL, Parquet und
  die Windows-Authentifizierung auf Versionen, die veröffentlichte
  Sicherheitshinweise beheben. Der SQL-Server-Treiber wechselt zu 0.13;
  `--tls-ca` behält seine restriktive Bedeutung und vertraut ausschließlich der
  bereitgestellten CA. `--max-wall-secs` bleibt die einzige Frist für die
  gesamte Erfassung.
- SQL Server liest Betriebssystemkapazität nur, wenn die Analyse von
  Nicht-Tabellen-Objekten angefordert wird (`--artifact-detail graph` oder
  `analyzed`). Andere Erfassungen zeichnen die Kapazitätsbereiche als nicht
  angefordert statt als fehlgeschlagenen Lesevorgang auf.
- Die englische Dokumentation bleibt maßgeblich. Übersetztes Markdown ist
ergänzend und enthält eine eigene Übersetzungshinweis.

### Präsentation

- Fügt der Präsentation eine Folie für Nicht-Tabellen-Objekte und eine separate
  Folie zur Artefaktkomplexität hinzu. Die Komplexitätsfolie erscheint nur,
  wenn Komplexität erfasst wurde, und zeigt die Abdeckung neben jedem Bereich,
  sodass unvollständige Nachweise nie als geringe Komplexität dargestellt
  werden.

## 1.5.1

### Erfassung und Datentreue

- Blueprint-Schema v6 bleibt erhalten; Katalogschätzungen, Beobachtungen aus
  Stichproben und nicht verfügbare Nachweise zur Aktualität von Statistiken
  werden unterschieden.
- Verbesserte Messung binärer Nutzlasten, Profilierung bereits komprimierter
begrenzte Kompressionsprüfungen. Verhältnisse aus unterschiedlichen `sample_encoding`-Werten sind nicht austauschbar; überprüfen Sie die Kodierung, bevor Sie Verhältnisse vergleichen.
- Begrenzte adaptive Wiederholungen der MySQL- und SQL-Server-Stichproben,
  einschließlich übergroßer Werte und Zeichensatzerweiterung. Verbleibende
  Präfixverzerrung wird dokumentiert, während die Metadaten zu den
  ursprünglichen Längen der Stichprobenwerte erhalten bleiben.
- Korrigierte Erkennung von MySQL-Kürzungen, wenn der Verbindungszeichensatz
  die zurückgegebene Bytelänge verändert.

### Betrieb und Prüfung

- Präzisierte Einrichtung dedizierter Konten mit minimalen Berechtigungen,
Vergleichs-Build-Verifizierung und die unterstützten Datenbankversionen.
- Aktualisierte maschinell übersetzte Dokumentation und Laufzeitformulierungen;
  Englisch bleibt maßgeblich, Übersetzungen bleiben ergänzend.
- Versionshistorie sowie Support- und Beitragsrichtlinien werden mit Quellen
  und Binärdateien ausgeliefert.
### Kompatibilität.

Die bestehenden Blueprints bleiben für den neuen Collector lesbar. Das Gegenteil ist nicht garantiert: die Version 1.5.0 des Readers lehnt das neue optionale Feld `sample_layout` ab, und ältere Versionen können die neuen Kompressions-Sample-Codierungen ablehnen. Verwenden Sie die gleiche Version, um eine Datei zu erstellen und daraus eine Präsentation zu erstellen.

Fixieren Sie das exakte Release-Artefakt und die Prüfsumme. Ergebnisse von einer bestimmten Version sind nicht garantiert, mit anderen Versionen übereinzustimmen.

## 1.5.0

Die vorherige Version bietet Erfassung mit Schema v6 für PostgreSQL, MySQL und
SQL Server, die Prüfung strukturierter Dateien, lokale Blueprint- und
Präsentationsausgabe sowie versionsabhängige Berechtigungsskripte. Die genauen
Quellen und Artefakte finden Sie beim
[Release-Tag](https://github.com/DBWarp/dbwarp-blueprint/releases/tag/v1.5.0).

Für Problemmeldungen siehe [SUPPORT.md](SUPPORT.md). Richtlinien für Beiträge
finden Sie in [CONTRIBUTING.md](CONTRIBUTING.md).
