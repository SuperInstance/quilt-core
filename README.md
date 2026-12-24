# quilt-core

The Quilt polyformalism core traits: **BIND / LINK / EFFECT / VIEW / TICK / FORGET** on any substrate.

## The claim

Quilt is one reactive grammar expressed on many substrates. A SUBLEQ tape, an `Any`-typed VM, a Q1.15 dial fabric, an edge silicon cell graph — different matter, same six operations.

This crate makes the claim **executable**. It defines the traits; each substrate crate implements them; a program written against the traits compiles and runs on any substrate.

## The 5+1 opcodes

| # | Op | What it does |
|---|-----|-------------|
| 0 | BIND | Associate a cell with a value |
| 1 | LINK | Connect two cells (topology) |
| 2 | EFFECT | Mutate a cell's state |
| 3 | VIEW | Read a cell's state (read-only) |
| 4 | TICK | Advance the cell's clock |
| 5 | FORGET | Remove / reset a cell's state (+1) |

The "+1" is FORGET — the operation that makes the system *reactive* rather than merely mutable.

## Substrates

- [quilt-vm](https://crates.io/crates/quilt-vm) — `Any`-typed cells
- [quilt-rust-vibe](https://crates.io/crates/quilt-rust-vibe) — Q1.15 16-dial cells
- [quilt-edge-arch](https://crates.io/crates/quilt-edge-arch) — heapless edge graph
- [quilt-subleq](https://crates.io/crates/quilt-subleq) — one-instruction tape

## License

MIT
