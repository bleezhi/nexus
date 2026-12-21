# NEXUS

NEXUS is an experimental, Rust-based network platform. The initial deployment runs on Uberspace and exposes an API and a separate web interface.

## Current deployment

| Component | Bind address | Public route |
|---|---:|---|
| NEXUS API | `0.0.0.0:8321` | `https://apis.bleez.uber.space/nexus` |
| NEXUS website | `0.0.0.0:8322` | `https://bleez.uber.space/nexus` |

Health endpoint: `GET /nexus/v1/health`

The API and website are separate systemd user services: `nexus` and `nexus-web`.

## Requirements

- Rust toolchain (Cargo)
- Uberspace 8 account for the provided deployment commands
- `git`, `curl`, `flock`, and `systemctl --user`
- The Uberspace `uberspace` command for first-time service registration

## First-time setup

Clone the repository into `/home/bleez/nexus`, then run:

```bash
cd ~/nexus
chmod +x scripts/nexusctl
./scripts/nexusctl setup
```

The setup command builds both binaries, registers the API and website services if they do not already exist, and enables an hourly deployment timer.

Configure the two HTTP backends once, if they are not already configured:

```bash
uberspace web backend add apis.bleez.uber.space/nexus PORT 8321 --keep-prefix --wait
uberspace web backend add bleez.uber.space/nexus PORT 8322 --keep-prefix --wait
```

Replace `PORT` with the positional keyword used by your installed Uberspace CLI (the documented command form is `URI PORT PORT_NUMBER`). Do not add duplicate backends. Check current routes with:

```bash
uberspace web backend list
```

## Management

```bash
./scripts/nexusctl setup    # build, register services, enable hourly updater
./scripts/nexusctl deploy   # fetch main, fast-forward, build, restart, health-check
./scripts/nexusctl timer    # install/enable hourly updater only
./scripts/nexusctl status   # show services, timer, and local health checks
```

The hourly timer runs the same deployment command. It does not deploy uncommitted changes and refuses non-fast-forward updates.

## Project layout

- `src/main.rs`: NEXUS API
- `src/bin/nexus-web.rs`: static website server
- `web/`: website assets
- `scripts/nexusctl`: combined setup, deployment, timer, and status script
- `docs/VOICE-0.1.md`: proposed NEXUS Voice architecture (design only)

## NEXUS Voice

NEXUS Voice is currently a design proposal, not a working telephone service. See [docs/VOICE-0.1.md](docs/VOICE-0.1.md). Native NEXUS numbers are not PSTN telephone numbers. PSTN connectivity requires a carrier and a suitable SIP/RTP network path; an HTTP web backend cannot proxy SIP or RTP.
