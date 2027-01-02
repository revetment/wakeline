# Security Policy

## Supported versions

The current release is `0.1.0-dev`, published as a pre-release. Security fixes go to `dev` first and reach `master` once they are confirmed.

## Report a vulnerability

Do not open a public issue. Send a private report through [GitHub Security Advisories](https://github.com/revetment/wakeline/security/advisories/new).

Tell us:

- the output of `wakeline version`, your operating system and CPU
- which part of the tool is affected, if you know
- how to reproduce it, using made-up data where you can
- what you think an attacker could do with it

Remove real passwords, personal data and customer log lines before you send anything.

We will reply in the advisory, try to reproduce the problem and tell you how we plan to fix it. We cannot promise a response time. Only test against systems you own.

## Security design

What the tool protects, and where it stops, is described in the [security model](docs/SECURITY_MODEL.md).
