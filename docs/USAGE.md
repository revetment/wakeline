# Usage guide

Wakeline keeps everything in one database file, shared by the command line, terminal UI and desktop window. Pick a file with `--db` or `WAKELINE_DB`.

## Try the demo

```bash
wakeline --db demo.db demo load
wakeline --db demo.db search "severity:high OR severity:critical"
wakeline --db demo.db alert list
```

You get made-up SSH, web, Windows and firewall logs with an attack buried in them, some alerts and a case. `demo clear` removes most of it. The demo saved queries and dashboard stay.

## Bring in your logs

```bash
wakeline ingest file examples/logs/ssh_auth.log
wakeline ingest file access.log --parser web_combined
wakeline ingest dir ./logs --glob "*.log"
```

The format is guessed from the first lines. Force it with `--parser` if the guess is wrong. `schema parser list` shows the choices, and `source test` previews a file without storing anything.

Repeated events in the same minute are stored once and counted. `--resume` continues from where the last read stopped, then exits. It does not keep watching the file. `ingest dir` always resumes.

In the desktop window you can also drop a file onto it.

## Search

```bash
wakeline search "host:bastion01 AND outcome:failure" --from -24h --limit 50
wakeline search "action:ssh_login" --format csv
```

Results come newest first, 100 by default and at most 10,000. Use `--tz` to set the time zone. The full syntax is in [QUERY_LANGUAGE.md](QUERY_LANGUAGE.md).

Save searches you repeat:

```bash
wakeline query save "Bastion failures" "host:bastion01 AND outcome:failure"
wakeline query run "Bastion failures" --format json
```

## Alerts and cases

```bash
wakeline alert list --status new
wakeline alert ack 1
wakeline alert assign 1 --to alice
wakeline alert note 1 --text "Checking the auth log"
wakeline case create "Brute force on bastion" --severity high
wakeline alert link-case 1 --case-id 1
wakeline case task 1 --add "Rotate the password"
wakeline case export 1 --report-format markdown --out case-1.md
wakeline alert close 1 --reason resolved
```

An alert is new, acknowledged, linked to a case or closed. Case reports can be Markdown, HTML, JSON or CSV. Rules are covered in [DETECTION_RULES.md](DETECTION_RULES.md).

## Looking after the database

```bash
wakeline doctor
wakeline audit verify
wakeline backup create snapshot.db
wakeline retention run --dry-run
wakeline retention run
wakeline storage vacuum
```

New databases keep 90 days or 5 million events, but nothing is deleted until you run retention. Vacuum gives the space back to your disk. Read what `doctor` prints, since it exits 0 even when it finds trouble.

`notifier run` shows desktop banners for new notifications. Automatic start at login only works on Linux.

## Desktop window

Start it with `wakeline gui` or just `wakeline`.

| Key | What it does |
|---|---|
| `Ctrl+K` | Command palette |
| `/` | Search |
| `Tab` | Next screen |
| `Up`, `Down` | Move in a list |
| `[` | Collapse the navigation |
| `a` | Acknowledge the selected alert (Alerts screen) |
| `d` | Load demo data (Overview screen) |
| `Ctrl+C` | Copy rows or search text |
| `Ctrl+E` | Export the table as CSV to a temporary folder |
| `Ctrl+Shift+E` | Export as JSON |
| `Ctrl+Shift+C` | Choose columns |
| `Ctrl+Z` | Undo a view change |
| `F1` | About and help |

Click a column header to sort. The `Alt+number` shortcuts shown beside the screen names do not work yet.

## Terminal UI

Start it with `wakeline tui`, or add `--monochrome` for no colour. `q` quits, `/` searches, `Tab` and `Shift+Tab` change screen, and `j` and `k` move. On the Alerts screen `a` acknowledges and `c` closes. `t` turns a rule on or off, `r` runs a saved query and `m` marks a notification read.

## Things to know

Secret redaction is partial, and the database is not encrypted. Network sources can be added but nothing listens for them. See [SECURITY_MODEL.md](SECURITY_MODEL.md) and [KNOWN_ISSUES.md](KNOWN_ISSUES.md).
