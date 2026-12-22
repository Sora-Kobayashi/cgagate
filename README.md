# cgagate

A small login gate for game servers, written in Rust. It hands out one-time
passes so a player who authenticated on the login server can enter a world
server without sending the password again.

- **One-time passes.** Each pass works once and expires after 10 minutes.
- **No trusted addresses.** Only a pass issued by the running process is
  accepted. The IP address written inside a pass never makes it valid.
- **Code reservation.** Servers can reserve a code so no other server takes it.
  Reservations are released when the server that holds them disconnects.
- **Self-contained.** One binary, no database, no config file, no `unsafe` code
  in this crate.

## How it works

```mermaid
sequenceDiagram
    participant P as Player
    participant L as Login server
    participant G as cgagate
    participant W as World server
    P->>L: account and password
    L->>G: issue a pass
    G-->>L: pass
    L-->>P: pass
    P->>W: pass
    W->>G: redeem the pass
    G-->>W: valid or not
```

Players never connect to cgagate. Only your own servers do.

## Quick start

You need a stable [Rust toolchain](https://rustup.rs).

```sh
git clone https://github.com/Sora-Kobayashi/cgagate.git
cd cgagate
cargo build --release
./target/release/cgagate -p 7777
```

`-p <port>` is required and is the only option. The gate listens on all IPv4
interfaces, so set up the firewall before starting it.

For a static Linux binary (this also works from Windows):

```sh
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
```

## Running it

- **Restarts:** everything is kept in memory. Restarting the gate drops all
  pending passes and reservations, and connected servers have to reconnect. If
  yours do not reconnect on their own, restart them too.
- **Limits:** up to 512 connections at once, one thread each. There is no idle
  or handshake timeout, because some servers connect early and only start
  talking after they finish loading.
- **Logs:** written to stderr, with UTC timestamps:

  ```text
       1,2026/12/22 11:15:44,gate listening at 0.0.0.0:7777
       2,2026/12/22 11:15:46,peer 127.0.0.1:33624 joined
  ```

## Security

**Never expose the port to the internet.** The gate does not authenticate the
servers that connect to it: anyone who can reach the port can issue a pass for
any account. Allow only your own servers in the firewall.

- The protocol uses RSA-2048 to exchange a 40-bit RC4 key. This is kept for
  compatibility with existing servers. It is weak and does not detect tampering,
  so use a private network or a VPN between machines.
- The `rsa` crate is affected by
  [RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071.html), a
  timing attack. Blinding is enabled, which reduces the risk but does not remove
  it.
- Logs contain complete passes, including ones not used yet. Keep them private.
- Pending passes and reservations have no memory cap.

## Development

```sh
cargo test
cargo clippy --all-targets
cargo fmt --check
```

The tests in `tests/` start a real gate and talk to it over TCP. They cover
single use, expiry, forged passes, slow handshakes and malformed input.

| Path | Contents |
|---|---|
| `src/listener.rs`, `src/conn.rs` | Connections, handshake and framing |
| `src/crypto.rs` | RSA key pair and RC4 |
| `src/msg/` | One file per message |
| `src/pass.rs`, `src/vault.rs` | Passes, single use and expiry |
| `src/state.rs` | Code reservations |
| `src/journal.rs` | Log output |

## License

[MIT](LICENSE)
