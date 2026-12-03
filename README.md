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
- O **WireSock Secure Connect SDK**, que traz o `wiresock-client.exe` (gratuito para uso
  pessoal e não comercial). **Você não precisa instalar à mão:** se ele faltar, o Umbra mostra
  um botão **Instalar o WireSock** na tela inicial, que usa o `winget` depois de você aceitar
  a licença. Para instalar por conta própria:
  `winget install NTKERNEL.WireSockVPNClientCLI`, ou baixe o instalador na
  [página do SDK](https://wiresock.net/wiresock-sdk). **Não** use a página principal de download
  do WireSock: ela leva ao aplicativo gráfico, que não traz o `wiresock-client.exe`.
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

Se a tela inicial avisar que falta o WireSock, clique em **Instalar o WireSock**, leia e aceite a
licença e aguarde (o Windows pode pedir permissão). Depois:

1. [Gere e baixe um `.conf` do Proton](#gerando-o-conf-do-proton) (passo a passo abaixo).
2. Abra o Umbra → **Perfil do Proton** → **Importar arquivo .conf**.
3. Volte para **Início** e clique no orbe. O Discord será reiniciado dentro do túnel.
4. Para conferir: a tela deve mostrar **Protegido**, com o tempo de conexão contando, e o
   log em *Diagnóstico* não deve ter erros. O restante do PC (navegador, jogos) continua com
   a sua conexão normal.

## Gerando o `.conf` do Proton

O Umbra não pede a sua senha do Proton: você gera uma configuração WireGuard no site do
Proton e importa o arquivo. Os passos seguem a
[página oficial do Proton](https://protonvpn.com/support/wireguard-configurations).

1. Entre em [account.protonvpn.com](https://account.protonvpn.com) e vá em
   **Downloads → WireGuard configuration**.
2. Dê um nome para a configuração (por exemplo `Umbra-US`) e escolha:
   - **Platform:** *Windows*.
   - **VPN options:** pode deixar o padrão. No plano gratuito, só o *VPN Accelerator* está
     disponível.
   - **Server:** escolha **um servidor do país por onde você quer que o Discord saia**.
     Se você aceitar o servidor recomendado, o Proton escolhe pela carga e pela sua
     localização — ou seja, normalmente um servidor perto de você.
3. Clique em **Create**.
4. Espere alguns segundos e clique em **Download** para salvar o arquivo `.conf`.
   O nome do arquivo costuma começar com o nome que você deu e o servidor
   (por exemplo `Umbra-US-101.conf`) — o prefixo do país (`US`, `BR`…) mostra de onde ele sai.
   Confira isso antes de importar.
5. Importe o arquivo no Umbra. Depois de importar, você pode apagar o `.conf` da pasta de
   downloads: o Umbra guarda uma cópia criptografada.

Dicas:

- **O arquivo contém uma chave privada.** Não publique nem envie o `.conf` a ninguém. Se
  vazar, remova essa configuração na mesma página do Proton (se a opção estiver disponível).
- **Quer trocar de país?** Gere outra configuração com outro servidor e use
  **Perfil do Proton → Trocar perfil** (com o Umbra desconectado).

Fechar a janela mantém o app na bandeja do sistema. **Sair** pelo menu da bandeja desconecta.

## Solução de problemas

**O Umbra diz que não encontrou o `wiresock-client.exe`.** É o programa que o Umbra usa para abrir o
túnel, e ele vem no pacote *WireSock Secure Connect SDK*. Instalar só o aplicativo gráfico do
WireSock (`NTKERNEL.WireSockVPNClient`, ou o executável baixado do site) **não** coloca esse
arquivo: numa instalação assim só apareceram `bin\WireSockConnect.exe` e
`command-line\wiresock-connect-cli.exe`, que o Umbra não usa. Confira:

```powershell
Test-Path "C:\Program Files\WireSock Secure Connect\sdk\wiresock-client.exe"
```

Se responder `False`, instale o pacote *WireSock Secure Connect SDK* e reabra o Umbra:

```powershell
winget install NTKERNEL.WireSockVPNClientCLI
```

Se mesmo assim não funcionar, abra uma [issue](https://github.com/Guilin-Git/umbra/issues) com o
resultado deste comando:

```powershell
Get-ChildItem "C:\Program Files", "C:\Program Files (x86)" -Recurse -Filter "wiresock*.exe" -ErrorAction SilentlyContinue | Select-Object FullName
```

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


