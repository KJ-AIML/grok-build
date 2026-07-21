# Security Policy

## Scope

This policy covers **Tracer**, an independent fork of the upstream Grok Build
project. Tracer is **not** affiliated with, sponsored by, or endorsed by xAI.

Please distinguish between:

1. **Vulnerabilities reproducible in the upstream Grok Build project** — these
   exist in first-party code that originated upstream (see [`UPSTREAM.md`](UPSTREAM.md)).
   They may be reportable to the upstream xAI security program, but Tracer
   maintainers do **not** direct Tracer-specific reports there without explicit
   authorization. Do not assume the upstream program accepts third-party fork
   reports.
2. **Vulnerabilities introduced by or specific to Tracer** — i.e. issues arising
   from the rebrand, configuration, migration logic, or any Tracer-authored
   change. These must **not** be sent to an xAI-owned security program.

## Reporting

- **Do not open public GitHub issues for security reports.**
- A **private Tracer security contact is not yet configured**. This must be
  established before any public release. Until a private contact is published,
  there is no supported channel for Tracer-specific vulnerability reports — do
  not invent one, and do not route Tracer-specific reports to xAI's HackerOne
  program as if it were Tracer-owned.
- If you are unsure whether an issue is upstream-reproducible or Tracer-specific,
  treat it as Tracer-specific.

## Upstream reference (not a Tracer channel)

The upstream xAI HackerOne program (`https://hackerone.com/x`) is referenced solely
for provenance of upstream-reproducible issues. It is **not** a Tracer-owned
channel and Tracer-specific reports should not be directed there.

## Status

Tracer security reporting: **unresolved** — a private contact must be
established before public release.
