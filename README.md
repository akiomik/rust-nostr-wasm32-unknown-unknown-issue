# rust-nostr-wasm32-unknown-unknown

This repository aims to reproduce an error that occurs when building and running a project dependent on the `nostr` crate with the `wasm32-unknown-unknown` target.

## Error Encountered

The following error occurs during the execution of the Wasm module:

```
Error: failed to run main module `target/wasm32-unknown-unknown/debug/rust_nostr_wasm32_unknown_unknown_issue.wasm`

Caused by:
    0: failed to instantiate "target/wasm32-unknown-unknown/debug/rust_nostr_wasm32_unknown_unknown_issue.wasm"
    1: unknown import: `__wbindgen_placeholder__::__wbindgen_describe` has not been defined
```

## Environment

* **OS**: macOS 26.1 Tahoe
* **LLVM**: stable 21.1.7
* **Rust**: 1.91.1
* **Wasmtime**: 39.0.1 (016380487 2025-11-24)
* **Dependency Crate**: `nostr` 0.44.0

## Reproduction Steps

1. Clone this repository

```bash
git clone https://github.com/akiomik/rust-nostr-wasm-unknown-unknown-issue
cd rust-nostr-wasm-unknown-unknown-issue
```

2. Build the project specifying the `wasm32-unknown-unknown` target

```bash
cargo build --target wasm32-unknown-unknown
```

> [!NOTE]
> On macOS 26.1, you might need to explicitly specify the LLVM paths when building (`brew install llvm` is required first):
> ```bash
> AR=/opt/homebrew/opt/llvm/bin/llvm-ar \
> CC=/opt/homebrew/opt/llvm/bin/clang \
> cargo build --target wasm32-unknown-unknown
> ```

3. Execute the built Wasm module using `wasmtime`.

```bash
wasmtime target/wasm32-unknown-unknown/debug/rust_nostr_wasm32_unknown_unknown_issue.wasm
```

Running this command will output the error message detailed in the "Error Encountered" section.

## Suspected Cause

The issue is likely caused by the default configuration in the `nostr` crate's `Cargo.toml`,
where `js` and `wasm-bindgen` related features are enabled for the `wasm32` target:

```toml
[target.'cfg(target_arch = "wasm32")'.dependencies]
getrandom = { version = "0.2", features = ["js"] }
instant = { version = "0.1", features = ["wasm-bindgen", "inaccurate"] }
```

These features introduce dependencies on a JavaScript runtime environment.
The `wasm32-unknown-unknown` target is a bare-metal environment that does not assume the presence of a JS runtime (like a browser or Node.js).
Consequently, the necessary imported functions (e.g., `__wbindgen_describe`) are missing at runtime, causing the instantiation error.
The error is resolved when these specific features are disabled.
