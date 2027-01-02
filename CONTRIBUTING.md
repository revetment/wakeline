# Contributing to Wakeline

Thanks for taking the time to contribute. Bug reports, fixes, parsers, detection rules and documentation improvements are all welcome.

## Using AI tools

If you use an AI tool, set its reasoning effort to at least high. Lower levels are not recommended for this codebase.

You are still responsible for everything you submit. Read it, understand it and run the checks.

## Asking questions

Open a question issue with the question template. The issue tracker is for bugs and concrete proposals.

## Reporting issues

Before you open an issue:

1. Read [Troubleshooting](docs/TROUBLESHOOTING.md) and [Known issues](docs/KNOWN_ISSUES.md).
2. Search open and closed issues for the same problem.

File one problem per issue and pick the matching form. A good bug report has:

- the output of `wakeline version` and your operating system
- the steps that reproduce the problem
- what you expected and what happened
- a small log sample with secrets and personal data removed

Do not report vulnerabilities in public issues. Follow the [Security Policy](SECURITY.md).

## Contributing code

For anything larger than a small fix, open an issue first so we can agree on the approach.

### Prerequisites

- Rust 1.89 or newer (`rust-toolchain.toml` selects `stable`)
- Python 3 for the repository scripts
- A C compiler for the bundled SQLite

On Debian or Ubuntu:

```bash
sudo apt-get install -y build-essential pkg-config libx11-dev libxkbcommon-dev libwayland-dev
```

### Setup

```bash
git clone https://github.com/revetment/wakeline.git
cd wakeline
cargo build --release --package wakeline-cli --bin wakeline
```

### Common tasks

| Command | What it does |
|---|---|
| `make test` | Run the workspace tests |
| `make check` | Run every local check |
| `make run` | Start the desktop app |
| `make run-tui` | Start the terminal interface |
| `make demo` | Load demo data and search it |
| `make fmt` | Format the code |

The code lives in `src/`, one crate per area. See [Architecture](docs/ARCHITECTURE.md) for how they fit together.

### Style

- Format with `cargo fmt` and keep `clippy` free of warnings.
- Do not add code comments. `scripts/check-no-comments.sh` rejects them.
- Add a test for every bug fix and new behaviour.
- Write documentation in plain language.

## Branches

| Branch | What it is for |
|---|---|
| `master` | The default branch and the stable code. It only changes for a final release or a confirmed fix. |
| `dev` | Daily work. It changes often, and your pull request goes here. |

## Submitting a pull request

1. Fork the repository and create a branch from `dev`. A clone starts on `master`, so run `git switch dev` first.
2. Make your change and run `make check`.
3. Write your commits as described below.
4. Open a pull request and describe your change. GitHub suggests `master` as the base, so change it to `dev`.

### Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/) with a scope, then a short body that says what changed and why.

```
fix(store): keep the read lock out of the audit write

Writing an audit row no longer waits for long searches.
```

### Pull request title

Write a plain sentence that starts with a verb, such as `Stop searches from blocking the audit log`. Do not copy a commit title.

### Pull request description

Say what you changed, why, and how to try it. Mention anything you could not run, and put the issue number after `Fixes #` if there is one. The [template](.github/PULL_REQUEST_TEMPLATE.md) has these headings and a checklist.

### Review and merge

A pull request needs one approval, passing checks and no open review threads. Pull requests into `dev` are rebase merged and you can delete your branch afterwards. Neither `dev` nor `master` accepts force pushes.

## Releases

When `dev` is ready for a final release, a maintainer opens a pull request from `dev` into `master` and then fast-forwards `master` to `dev`, so the two branches keep the same history. The release is then tagged on `master` as `v<version>`, matching the version in `Cargo.toml`. The release workflow builds the binaries and creates a draft release.

## Contact

For anything that does not belong in an issue, write to volanthe@proton.me.
