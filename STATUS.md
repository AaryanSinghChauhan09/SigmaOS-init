# SigmaOS-init — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-17 · **License:** `GPL-3.0-or-later` · **Maturity:** `Alpha`

## 1. Current Working Status

- **Description:** Init-system detector and unified service-command adapter for SigmaOS
- **Category / Domain:** `system` (Init System & Service Supervision)
- **Primary Language:** `Rust` · **Source Files:** 1 (55 non-empty LOC) · **Dedicated Test Files:** 0
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** None declared
- **Depends On:** SigmaOS-system

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-init-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** systemd unit/socket activation, OpenRC dependency graphs, runit/s6 lightweight supervision, FreeBSD rc.d.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Beta`
- **Test evidence:** cargo test: 8 unit + 1 integration tests incl. sysvinit/systemd/openrc/runit/s6 detection and command mapping; CI green (run 51562324581); clippy/fmt clean
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
