# Command reference

Every command accepts `--db <path>` (`WAKELINE_DB`) to choose the database file
and `--format table|json|csv` to choose the output. The list below is generated
from `src/cli/src/args.rs` by `scripts/cli-surface.py --write`; change the
argument definitions, not this file.

## Exit codes

| Code | Meaning |
|---|---|
| `0` | Success |
| `2` | Rejected input: validation, query syntax, or a listener bound outside loopback |
| `3` | The requested record does not exist |
| `4` | `audit verify` found a broken hash chain |
| `5` | Storage or filesystem failure |
| `6` | A line or a file could not be parsed |

## Commands

### gui

Launch the desktop application.

```
wakeline gui
```

### tui

Launch the full-screen terminal interface.

```
wakeline tui [--monochrome] [--frames <frames>]
```

### source

Register, inspect, and test log sources.

```
wakeline source add <name> [--kind file_batch] [--location <location>] [--glob <glob>] [--parser json_lines] [--tz UTC] [--rate-limit 50_000] [--group default]
wakeline source disable <id>
wakeline source enable <id>
wakeline source list
wakeline source remove <id>
wakeline source show <id>
wakeline source test <file> [--parser <parser>]
```

### ingest

Read files or directories into the event store.

```
wakeline ingest dir <path> [--glob *.log] [--parser <parser>]
wakeline ingest file <path> [--source <source>] [--parser <parser>] [--resume]
wakeline ingest status
```

### search

Run a query against normalized events.

```
wakeline search <query> [--from <from>] [--to <to>] [--tz UTC] [--limit 100]
```

### query

Save, run, and move named queries.

```
wakeline query delete <name>
wakeline query export <file>
wakeline query import <file>
wakeline query list
wakeline query run <name> [--limit 100]
wakeline query save <name> <query> [--description]
```

### schema

Inspect the built-in parsers and try a sample line.

```
wakeline schema parser list
wakeline schema parser show <name>
wakeline schema parser test <line> [--parser <parser>]
```

### rule

Create, test, version, and move detection rules.

```
wakeline rule add <name> [--query <query>] [--severity high] [--threshold 5] [--window 120] [--key <key>] [--description]
wakeline rule disable <id>
wakeline rule edit <id> [--threshold <threshold>] [--window <window>] [--severity <severity>]
wakeline rule enable <id>
wakeline rule export <file>
wakeline rule history <id>
wakeline rule import <file> [--dry-run]
wakeline rule list
wakeline rule test <id> [--limit 5000]
```

### alert

Work the alert queue.

```
wakeline alert ack <ids>
wakeline alert assign <id> [--to <to>]
wakeline alert close <ids> [--reason resolved]
wakeline alert link-case <alert id> [--case-id <case id>]
wakeline alert list [--status <status>]
wakeline alert note <id> [--text <text>]
wakeline alert show <id>
```

### case

Work investigation cases, notes, tasks, and exports.

```
wakeline case create <title> [--severity high] [--owner <owner>]
wakeline case export <id> [--report-format markdown] [--out <out>]
wakeline case list
wakeline case note <id> [--text <text>]
wakeline case show <id>
wakeline case task <id> [--add <add>] [--complete <complete>]
```

### dashboard

Inspect and export custom dashboards.

```
wakeline dashboard export <name> [--out <out>]
wakeline dashboard list
wakeline dashboard show <name>
```

### retention

Set and run per-group retention policies.

```
wakeline retention run [--dry-run]
wakeline retention set [--group default] [--max-age-days <max age days>] [--max-events <max events>] [--max-bytes <max bytes>]
wakeline retention show
```

### storage

Inspect and compact the database file.

```
wakeline storage check
wakeline storage show
wakeline storage vacuum
```

### notifier

Install and drive the background notifier.

```
wakeline notifier install
wakeline notifier run [--once]
wakeline notifier status
wakeline notifier uninstall
```

### audit

Verify the hash chain and read audit rows.

```
wakeline audit show [--limit 50]
wakeline audit verify
```

### config

Read, validate, and move settings.

```
wakeline config export <file>
wakeline config get <key>
wakeline config icons <cmd>
wakeline config import <file>
wakeline config list
wakeline config set <key> <value>
wakeline config theme <choice>
```

### backup

Create and restore online database copies.

```
wakeline backup create <path>
wakeline backup restore <path>
```

### demo

Load or remove synthetic demo data.

```
wakeline demo clear
wakeline demo load
```

### doctor

Run offline health checks.

```
wakeline doctor
```

### version

Print the version, operating system, and architecture.

```
wakeline version
```

### completions

Write shell completion scripts.

```
wakeline completions <shell>
```

### manpage

Write the manual page.

```
wakeline manpage
```
