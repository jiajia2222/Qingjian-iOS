# Qingjian Clipboard Relay Server

Standalone zero-knowledge TCP rendezvous relay for Qingjian cross-public-network clipboard sync.

## Security Model

- The relay **never** sees plaintext clipboard items, pairing codes, or Noise XX keys.
- All SPAKE2 pairing and Noise XX (`Noise_XX_25519_ChaChaPoly_BLAKE2s`) encryption run end-to-end between your paired devices over the relayed byte stream.
- Optionally set `RELAY_TOKEN` to restrict relay access to your own devices.

## Quick Start with Docker Compose

```bash
cd relay-server
RELAY_TOKEN="your-secret-token" docker compose up -d --build
```

## Build & Run Locally

```bash
cd relay-server
RELAY_TOKEN="your-secret-token" cargo run --release
```
