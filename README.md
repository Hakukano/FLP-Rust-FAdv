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

## Editor support

[`fadv.d.luau`](fadv.d.luau) declares the `dialog`, `defaults` and `steps` globals and their types for [luau-lsp](https://github.com/JohnnyMorganz/luau-lsp), which gives completion, hover and warnings for misspelled fields in scripts. Scripts don't need type annotations, so this works for the `lua54` runtime too as long as the scripts stay within the common subset.

`extras` depends on the host, so declare it in your own definitions file, e.g. `declare extras: { actors: { [string]: { name: string } } }`.

VS Code settings for the "Luau Language Server" extension, with `.lua` scripts treated as Luau:

```json
{
	"luau-lsp.platform.type": "standard",
	"luau-lsp.sourcemap.enabled": false,
	"luau-lsp.types.definitionFiles": ["fadv.d.luau", "my_extras.d.luau"],
	"files.associations": { "*.lua": "luau" }
}
```

`tests/definitions.rs` checks that the types match the tables scripts actually get.

## Testing

```sh
cargo test
cargo test --no-default-features --features luau
```
