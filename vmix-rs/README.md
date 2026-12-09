# vmix-rs

A Rust library for interacting with vMix via TCP and HTTP APIs.

[![Crates.io](https://img.shields.io/crates/v/vmix-rs.svg)](https://crates.io/crates/vmix-rs)
[![Documentation](https://docs.rs/vmix-rs/badge.svg)](https://docs.rs/vmix-rs)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## Features

This library is organized into separate crates for different use cases:

- **vmix-core**: Core data structures (XML parsing optional via `xml` feature)
- **vmix-tcp**: TCP API client
- **vmix-http**: HTTP API client (async)
- **vmix-shortcuts**: Embedded vMix shortcut function catalog
- **vmix-rs**: Convenience wrapper (this crate)

## Installation

### Desktop Applications

```toml
[dependencies]
# Both TCP and HTTP support
vmix-rs = { version = "0.3.0", features = ["full"] }

# TCP only
vmix-rs = { version = "0.3.0", features = ["tcp"] }

# HTTP only
vmix-rs = { version = "0.3.0", features = ["http"] }
```

### WebAssembly

```toml
[dependencies]
# With XML parsing support
vmix-core = { version = "0.3.0", features = ["xml"] }
```

### Embedded Systems (no_std)

```toml
[dependencies]
# Struct definitions only (lightweight)
vmix-core = "0.3.0"

# With XML parsing (if needed)
vmix-core = { version = "0.3.0", features = ["xml"] }
```

## Usage

### Desktop Applications

```rust
use vmix_rs::{VmixApi, HttpVmixClient};
use std::time::Duration;

// TCP API
let client = VmixApi::new("127.0.0.1:8099".parse()?, Duration::from_secs(5))?;

// HTTP API
let http_client = HttpVmixClient::new("127.0.0.1:8088".parse()?, Duration::from_secs(5));
```

### WebAssembly

```rust
use vmix_core::{Vmix, from_str};

// Fetch XML from vMix via your HTTP client
// let xml = fetch_xml_from_vmix().await?;

// Parse XML to strongly-typed structures
let vmix_state: Vmix = from_str(&xml)?;
println!("Active input: {}", vmix_state.active);
```

### Embedded Systems (Embassy, etc.)

```rust
#![no_std]
extern crate alloc;

use vmix_core::Vmix;

// Option 1: Use struct definitions only
// Manually populate structs from TCP XMLTEXT commands
// Example: XMLTEXT vmix/active -> "1"

// Option 2: With XML parsing (requires 'xml' feature)
#[cfg(feature = "xml")]
use vmix_core::from_str;

#[cfg(feature = "xml")]
fn parse_vmix_xml(xml: &str) -> Result<Vmix, quick_xml::DeError> {
    from_str(xml)
}
```

## vMix 30 support

Version 0.3.0 targets vMix 30 and covers everything vMix 30 added to the
developer APIs. Everything below was verified against a live
vMix Pro 30.0.0.25 instance.

- **Replay API** — new `GET /ReplayAPI/` endpoint and `REPLAYXML` /
  `REPLAYXMLTEXT` TCP commands. Parsed into `Replay` / `ReplayChannel`.
- **Replay Events API** — new `GET /ReplayEventsAPI/` endpoint and
  `REPLAYEVENTSXML` / `REPLAYEVENTSXMLTEXT` TCP commands. Parsed into
  `ReplayEvents` / `ReplayEvent`, covering the 20 event lists.
- **Replay capacity** — channels A–D and up to 16 camera angles
  (`ReplayDCamera16`), 20 event lists (`ReplaySelectEvents20`).
- **Outputs 5–8** — `SetOutput5`..`SetOutput8` shortcuts and outputs 1–8 in
  the `<outputs>` element, including the new `omt` attribute.
- **16 overlay slots** in the state XML (still 8 assignable overlays).
- **New shortcuts** — `ReplaySelectEventsByID`, `ReplaySetEventCamerasByID`,
  `ReplayExportAllEvents`, `ReplayJumpFramesAccelerated*`, `OMTPreviewOn`/`Off`,
  `SetMasterGain`/`SetBus*Gain`, `ColorCorrection*`, `SetLayerDynamic`,
  `SetProductionClock*` and more. The embedded catalog now holds all 894
  functions from the vMix 30 Shortcut Function Reference.
- **TCP greeting** — vMix 30 sends `VERSION OK <version>` immediately after the
  connection is established. It surfaces as `RecvCommand::VERSION`, so readers
  must tolerate an unsolicited event before the first response.

```rust,ignore
use vmix_rs::HttpVmixClient;
use std::time::Duration;

# async fn example() -> anyhow::Result<()> {
let client = HttpVmixClient::new("127.0.0.1:8088".parse()?, Duration::from_secs(5));

let replay = client.get_replay_state().await?;
println!("channel mode: {}", replay.channel_mode);
if let Some(channel) = replay.channel_by_name("A") {
    println!("A playing: {:?} at {}", channel.playing, channel.timecode.as_deref().unwrap_or_default());
}

let events = client.get_replay_events().await?;
for event in events.events() {
    println!("{}: {} -> {}", event.id, event.in_point, event.out_point);
}
# Ok(())
# }
```

Over TCP the same data is available through the new commands:

```rust,ignore
use std::time::Duration;
use vmix_rs::commands::RecvCommand;

// vMix 30 greets the connection with VERSION, so drain it first.
api.request_replay_xml()?;
let replay = match api.try_receive_command(Duration::from_secs(5))? {
    RecvCommand::REPLAYXML(xml) => vmix_core::replay_from_str(&xml.body)?,
    other => panic!("unexpected {other:?}"),
};

// The events document works the same way.
api.request_replay_events_xml()?;
let events = match api.try_receive_command(Duration::from_secs(5))? {
    RecvCommand::REPLAYEVENTSXML(xml) => vmix_core::replay_events_from_str(&xml.body)?,
    other => panic!("unexpected {other:?}"),
};
```

## Examples

```bash
# TCP client
cargo run --example cli --features tcp

# HTTP client
cargo run --example http_example --features http

# TCP/HTTP comparison
cargo run --example tcp_http_comparison --features full
```

## Releasing

The release process (version bump, tag push, crates.io credentials) is documented in
[docs/RELEASING.md](docs/RELEASING.md).

## License

MIT

## Author

Shugo Kawamura ([@FlowingSPDG](https://github.com/FlowingSPDG))
