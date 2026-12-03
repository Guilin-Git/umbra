# Umbra 

Um app para Windows que coloca **só o Discord** dentro da sua VPN do Proton. O resto do
computador (navegador, jogos, downloads) continua na sua conexão normal.

> **Status:** v0.1.0 — primeira versão de testes. Feito para uso pessoal e de amigos.
> Não é afiliado ao Discord, ao Proton nem ao WireSock.

## Como funciona

O Umbra usa o [WireSock Secure Connect](https://www.wiresock.net/) (antigo WireSock VPN Client), que consegue enviar para o
túnel WireGuard apenas os programas que você escolher. O Umbra gera a configuração com
`AllowedApps = Discord.exe, Update.exe`, inicia o WireSock e reinicia o Discord para que ele já
abra dentro do túnel. Ao desconectar, tudo volta ao normal.

## Requisitos

- Windows 10 ou 11 (64 bits)
- [WireSock Secure Connect](https://www.wiresock.net/wiresock-vpn-client/download) instalado
  (`winget install NTKERNEL.WireSockVPNClient`)
  (gratuito para uso pessoal)
- Uma conta do Proton VPN
- Discord instalado (estável, PTB ou Canary)

## Instalação

Baixe o instalador (`Umbra_x.y.z_x64-setup.exe`) na página de
[Releases](https://github.com/Guilin-Git/umbra/releases) ou, para versões de teste, no
artefato `umbra-windows-installer` da última execução do
[CI](https://github.com/Guilin-Git/umbra/actions).

O Windows pode mostrar o aviso do SmartScreen porque o instalador não é assinado.
Clique em *Mais informações → Executar assim mesmo* se você confia na origem.
O Umbra pede permissão de administrador ao abrir — o WireSock exige isso.

## Primeiros passos

1. Em [account.protonvpn.com/downloads](https://account.protonvpn.com/downloads), em
   **WireGuard configuration**, crie uma configuração (qualquer servidor) e baixe o `.conf`.
2. Abra o Umbra → **Perfil do Proton** → **Importar arquivo .conf**.
3. Volte para **Início** e clique no orbe. O Discord será reiniciado dentro do túnel.
4. Para conferir: com o Umbra conectado, o Discord sai pelo servidor do Proton, enquanto o
   navegador continua com o seu IP de sempre (compare em um site como `ip.me`, no navegador, antes e depois).
   O IP que o Discord usa não aparece facilmente; o sinal mais prático é a tela mostrar
   **Protegido** e o log em *Diagnóstico* sem erros.

Fechar a janela mantém o app na bandeja do sistema. **Sair** pelo menu da bandeja desconecta.

## Segurança e privacidade

- Sem telemetria; o app não faz requisições de rede por conta própria.
- Perfil criptografado no disco com DPAPI (preso à sua conta do Windows).
- O `.conf` temporário usado pelo túnel é apagado ao desconectar, em falhas e na próxima abertura.
- Logs saem sem chaves, IPs, e-mails e nomes de usuário.
- Perfis que executam comandos (`PostUp` etc.) são recusados.

Detalhes em [SECURITY.md](SECURITY.md) e [docs/ESCOPO.md](docs/ESCOPO.md).

## Limitações conhecidas

- Login direto com a conta do Proton ainda não existe (importar o `.conf` é o caminho da v0.1).
- Só Windows.
- O instalador não é assinado digitalmente.

## Desenvolvimento

Veja o [CONTRIBUTING.md](CONTRIBUTING.md). Em resumo:

```bash
pnpm install
pnpm test                 # testes da interface
cargo test -p umbra-core  # testes do núcleo
pnpm tauri dev            # só no Windows (precisa de Rust e do WebView2)
```

Estrutura: `crates/umbra-core` (lógica pura e testável), `src-tauri` (casca Tauri, bandeja,
integração com o Windows) e `src` (interface React + Tailwind).

## Licença

[GPL-3.0-or-later](LICENSE). O WireSock tem licença própria; veja
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).


