# Service

The service is FormSlot's small HTTP server on 127.0.0.1, one per data folder. It answers the HTTP API under `/api`, MCP at `POST /mcp`, and Substrate's Slots panel. It starts on demand, holds leases from its clients, and stops by itself when idle.

## Layout

| Path | What lives there |
| --- | --- |
| `core/src/http.rs` | The std-only loopback server and its checks (token, Host, Origin) |
| `core/src/api.rs` | The route table: health, leases, shutdown, corpora, and `/mcp` |
| `core/src/lifecycle.rs` | Leases (90 seconds without a heartbeat, at most 64) and the idle stop (10 minutes) |
| `core/src/discovery.rs` | The lock, the service file, the token and the pid check |
| `core/src/config.rs` | `FORMSLOT_PORT` (5645, or 0 for a free port) and the data folder |
| `cli/src/service_cmd.rs` | `serve`, `start`, `stop`, `status`, `doctor` |

## How it works

`formslot serve [--detach]` runs the service; `start` starts it in the background if none runs, waits for it and prints its port and pid; `stop` stops it gracefully; `status` reports health, leases and idle time. A client takes a lease (`POST /api/lease`) and renews it; with no lease and no request for `FORMSLOT_IDLE_MINUTES` the service stops (`FORMSLOT_IDLE_SECONDS` overrides it for checking). The service file in the data folder carries the port and token for local clients.

## The contract

1. Listen on 127.0.0.1 only, and check the token, the Host and the Origin on every request.
2. One service per data folder; a second start finds the first through the lock.
3. A new route goes in `core/src/api.rs` and into `docs/CONTRACT.md` in the same change.

## Related

[[Architecture]] · [[Agents-and-MCP]] · [[Troubleshooting]]
