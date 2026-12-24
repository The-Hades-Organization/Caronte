# Caronte

[English](README.md) · **Português (Brasil)**

Caronte: ferramenta do Hades, reescrita em Rust.

## Crates

- `crates/caronte-core`: regra de negócio, sem interface.
- `crates/caronte-cli`: binário `caronte` (clap).
- `crates/caronte-app`: view gpui exportada e binário `caronte-app`.

## Estado

- **CLI:** `pack`, `unpack` e `brief`, com as mesmas flags do `hades caronte` em TypeScript (`--out`,
  `--with-journal`, `--allow`, `--dry-run`).
- **App:** o `caronte-app` tem as telas Planos, Prévia do pack, Pacotes, Retomar e Configurações, com a travessia do
  plano (estacionar → empacotar → retomar), os pacotes do plano aberto primeiro e o `--with-journal` no comando do
  pack; a view também roda embutida no painel do Hades (`FerramentaEmbutida`, Hades-UI v0.3.1, hades-core v0.2.7).
- **Ligar no Hades:** com `HADES_CARONTE_IMPL=rust` (Configurações, grupo Orquestração), o `hades caronte …` passa a
  chamar o binário `caronte` do `HADES_CARONTE_BIN` ou do PATH; sem o binário o comando falha com código 69, sem voltar
  ao TypeScript. O padrão `ts` segue usando a versão em TypeScript.

## Relação com o Hades-Skill

Faz parte da reescrita em Rust das ferramentas do [Hades-Skill](https://github.com/The-Hades-Organization/Hades-Skill). O Hades-Skill continua sendo a fonte até o corte, quando passa a chamar o binário.

## Licença

MIT. Veja `LICENSE`.
