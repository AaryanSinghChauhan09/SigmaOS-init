# SigmaOS-init

Init-system detector and unified service-command adapter for SigmaOS —
lets tools address services the same way regardless of which init
backend is running.

- **Category:** System
- **Language:** Rust

## Backends

`systemd`, `openrc`, `runit`, `s6` — the swappable init backends SigmaOS
supports (see also the `sigmaos-alt-init` conventions).

## How it works

- `detect` reads `/proc/1/comm` and probes `/run/systemd/system`,
  `/run/openrc`, `/run/runit`, `/run/service` to identify the active
  backend (prints `unknown` if none match). Detection is factored into
  `detect_init_from` for testability.
- `service-cmd <backend> <action> <service>` validates the service name
  (rejects spaces, `/`, newlines) and prints the backend-specific
  command — it does **not** execute it. Coverage differs per backend:
  systemd gets `systemctl <action>`; openrc uses `rc-service` for
  start/stop/restart/status and `rc-update add|del <svc> default` for
  enable/disable; runit uses `sv up|down|restart|status` plus symlinks
  into `/var/service`; s6 uses `s6-svc`/`s6-svstat`/`s6-rc-update`.

## CLI

```
sigmaos-init detect
sigmaos-init list-backends
sigmaos-init service-cmd <backend> <action> <service>
```

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Depends on

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management
