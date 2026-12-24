# Caronte

**English** · [Português (Brasil)](README.pt-BR.md)

Caronte: a Hades tool, rewritten in Rust.

## Crates

- `crates/caronte-core`: business rules, no interface.
- `crates/caronte-cli`: the `caronte` binary (clap).
- `crates/caronte-app`: exported gpui view and the `caronte-app` binary.

## Status

- **CLI:** `pack`, `unpack` and `brief`, with the same flags as the TypeScript `hades caronte` (`--out`,
  `--with-journal`, `--allow`, `--dry-run`).
- **App:** `caronte-app` has the screens Planos (plans), Prévia do pack (pack preview), Pacotes (packages), Retomar
  (resume) and Configurações (settings), with the plan's crossing (park → pack → resume), the open plan's packages
  first and `--with-journal` in the pack command. The view also runs embedded in the Hades panel
  (`FerramentaEmbutida`, Hades-UI v0.3.1, hades-core v0.2.7).
- **Enable it in Hades:** with `HADES_CARONTE_IMPL=rust` (Configurações, Orquestração group), `hades caronte …` calls
  the `caronte` binary from `HADES_CARONTE_BIN` or from PATH. Without the binary the command fails with code 69 and
  does not fall back to TypeScript. The default `ts` keeps using the TypeScript version.

## Relationship with Hades-Skill

This is part of the Rust rewrite of the [Hades-Skill](https://github.com/The-Hades-Organization/Hades-Skill) tools. Hades-Skill remains the source until the cutover, when it starts calling the binary.

## License

MIT. See `LICENSE`.
