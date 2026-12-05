# FLP-Rust-Fearless-Adventurer

Fading lumine project - Rust - Fearless Adventurer

## Lua runtime

Scripts are run by [mlua](https://github.com/mlua-rs/mlua). The Lua runtime is selected by a feature flag. Exactly one of them must be enabled.

| Feature | Runtime | Sandbox |
| --- | --- | --- |
| `lua54` (default) | Lua 5.4 | None |
| `luau` | Luau | Enabled. Libraries, builtin metatables and globals are read-only. Global writes go to a per-script environment |

mlua can only be built with one runtime, and Cargo unifies its features across the whole dependency graph. If your project also depends on mlua, enable the same runtime there.

Lua 5.4 (default):

```toml
[dependencies]
fearless-adventurer = { git = "https://github.com/Hakukano/FLP-Rust-FAdv.git" }
```

Luau:

```toml
[dependencies]
fearless-adventurer = { git = "https://github.com/Hakukano/FLP-Rust-FAdv.git", default-features = false, features = ["luau"] }
```

Scripts that should run on both runtimes must stay within the common subset, i.e. avoid Lua 5.4 only syntax such as `goto`, `<const>`, `<close>`, integer subtypes and bitwise operators.

## Testing

```sh
cargo test
cargo test --no-default-features --features luau
```
