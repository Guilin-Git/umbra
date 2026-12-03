# Contribuindo

Obrigado por querer ajudar! O projeto é pequeno e pessoal, mas segue práticas simples para
continuar fácil de manter e de auditar.

## Ambiente

- Node 22 e [pnpm](https://pnpm.io/) 10
- Rust estável (`rustup`)
- Para rodar o app (`pnpm tauri dev`): Windows com WebView2 e o WireSock instalado

```bash
pnpm install
```

## Estrutura

| Pasta                | O que tem                                                      |
| -------------------- | -------------------------------------------------------------- |
| `crates/umbra-core`  | Lógica sem dependência de Windows/Tauri, toda testada com fakes |
| `src-tauri`          | Casca Tauri: janela, bandeja, comandos, DPAPI                  |
| `src`                | Interface React + Tailwind                                     |

Regra de ouro: lógica nova vai para o `umbra-core` atrás de uma *trait*, para ser testável
sem o Windows. A casca fica fina.

## Fluxo de trabalho

1. Crie uma branch a partir da `main`: `feat/nome`, `fix/nome`, `docs/nome`, `ci/nome`…
2. Faça commits pequenos no padrão **Conventional Commits**.
3. Abra um Pull Request para a `main`; o CI precisa passar.

### Conventional Commits

```
tipo(escopo opcional): descrição curta no imperativo
```

Tipos: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.
Mudança que quebra compatibilidade leva `!` (`feat(core)!: …`). O CI confere
(`scripts/check-commits.sh`).

## Testes e qualidade

```bash
cargo fmt --all
cargo clippy -p umbra-core --all-targets -- -D warnings
cargo test -p umbra-core

pnpm format && pnpm lint && pnpm typecheck && pnpm test && pnpm build
```

- Toda mudança de comportamento traz teste novo ou ajustado.
- Os testes do `src-tauri` não rodam no CI (o binário pede administrador no Windows); o CI
  garante que ele compila e passa no clippy.
- Nunca coloque chaves reais em testes: use as fictícias de `crates/umbra-core/tests/fixtures`.
- Não registre dados sensíveis em logs; passe tudo por `redact`.

## Changelog

Mudanças visíveis ao usuário entram em `CHANGELOG.md` (formato
[Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/)), na seção *Não lançado*.
