# desktop

A Rune desktop starter with a light switch that animates when toggled.

## Run

Run these commands from this directory. Rustup selects Rust 1.99.1 from `rust-toolchain.toml`.

```sh
cargo run --locked
```

## Develop with the Rune CLI

```sh
rune dev
```

Rune watches `src/view.rs` and relaunches the app when it changes. With Dioxus CLI `0.7.10` installed, Rune can patch function-body edits live.

## Verify

```sh
rune check
cargo test
cargo run --locked -- --snap target/preview.png --scene on
```

## Rune pin

Pinned to Rune `dev` revision `2d290c880c39`. After changing the Rune revision, refresh `Cargo.lock` and run `rune check`.
