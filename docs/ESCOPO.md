# Umbra — escopo do projeto

> **Nome provisório.** Troque quando quiser; o resto do documento não depende dele.

Um app de desktop com design moderno que coloca **apenas o Discord** dentro de um túnel WireGuard do **Proton VPN**. O resto do PC (navegador, jogos, streaming) continua na conexão normal. O usuário entra com a **própria conta Proton**.

**Uso previsto:** pessoal e entre amigos, sem fins comerciais. As prioridades são ser **seguro, auditável (código aberto, sem telemetria) e funcionar bem**.

Referência principal: [insxnsive/brisa](https://github.com/insxnsive/brisa), um app nativo para Windows (.NET/WPF) que faz o mesmo. Ele é um fork do [bezumiya/GoLiveBypass](https://github.com/bezumiya/GoLiveBypass). Outras referências de UI e arquitetura: [TunnlTo](https://github.com/TunnlTo/desktop-app) (Tauri + React + Tailwind, split tunnel com WireSock).

---

## 1. Problema

VPN de sistema inteiro tem custo: aumenta ping em jogos, quebra serviços que bloqueiam IP de VPN e passa tráfego que não precisa. O usuário quer a VPN **só no Discord**.

## 2. Objetivo e critérios de sucesso

**Objetivo:** conectar, com um clique, só o Discord ao Proton VPN.

O MVP está pronto quando:

- [ ] O usuário entra com a conta Proton (ou importa um `.conf`) e vê um botão **Conectar**.
- [ ] Só `Discord.exe` e `Update.exe` passam pelo túnel. Um teste de IP no navegador mostra o IP real; um teste dentro do Discord mostra o IP do Proton.
- [ ] Desconectar restaura tudo ao normal, sem sobras de rota, DNS ou serviço.
- [ ] Se o túnel cair, o Discord não vaza pela conexão normal (kill switch só do Discord).
- [ ] Nenhuma senha é gravada em disco.
- [ ] Instalador funciona sem precisar de terminal.

## 3. Fora do escopo (por enquanto)

- VPN de sistema inteiro ou outros apps além do Discord (fica para a v2: "lista de apps").
- Outros provedores de VPN (ficam para depois do MVP; a camada de provedor será abstraída desde o início).
- Burlar bloqueios de plataforma ou do Discord além do roteamento de rede.
- Servidor próprio, conta própria ou qualquer backend na nuvem.
- Telemetria de uso.

## 4. Como funciona (visão técnica)

```
 ┌─────────────┐   IPC    ┌────────────────┐        ┌────────────────────┐
 │  UI (app)   │ ───────► │  Core / serviço│ ─────► │ WireSock (WFP +    │
 │  Tauri/React│          │  (Rust)        │        │ adaptador virtual) │
 └─────────────┘          │                │        └────────────────────┘
                          │  ├ Proton auth │  AllowedApps = Discord.exe;Update.exe
                          │  ├ Perfis .conf│
                          │  ├ Discord ctrl│  → reinicia o Discord ao conectar
                          │  └ Diagnóstico │
                          └────────────────┘
```

**Roteamento por app.** O WireSock aplica um filtro WFP que só captura o tráfego dos executáveis listados em `AllowedApps` (documentação: [wiresock.net](https://wiresock.net/documentation/wiresock-secure-connect/key-features.html)). É o mesmo método usado pelo Brisa e pelo GoLiveBypass.

**Perfil WireGuard do Proton.** O Proton segue a especificação aberta do WireGuard, então qualquer cliente compatível funciona com um arquivo `.conf` gerado na conta ([guia oficial](https://protonvpn.com/support/wireguard-configurations)). Duas formas de obter o perfil:

| Modo | Como | Prós | Contras |
|---|---|---|---|
| **A. Importar `.conf`** (MVP) | Usuário baixa em account.protonvpn.com → Downloads → WireGuard | Simples, oficial, estável | Mais passos para o usuário |
| **B. Login com a conta** (v1.1) | App autentica na API do Proton e gera o perfil sozinho (o Brisa usa um gerador `proton-confgen` + WebView2 para o CAPTCHA) | Experiência de um clique | API não documentada para terceiros, pode quebrar; revisar os termos do Proton antes de publicar |

**Ciclo de conexão.**
1. Validar perfil (chaves, endpoint, DNS) e sanitizar `AllowedApps`.
2. Pegar um *lock* global (só uma instância mexe na rede).
3. Configurar e iniciar o túnel WireSock.
4. Fechar e reabrir o Discord (o app avisa antes: sair de chamadas).
5. Rodar testes de DNS/HTTPS/rota em segundo plano, apenas como diagnóstico.
6. Ao desconectar: parar só o que o app iniciou, limpar DNS e regras.

## 5. Funcionalidades

**MVP (v0.1)**
- Importar `.conf` do Proton; armazenar protegido (DPAPI / Credential Manager).
- Conectar / desconectar com um botão; status claro (desconectado, conectando, protegido, erro).
- Roteamento só do Discord (estável + PTB + Canary, se instalados).
- Ícone na bandeja; fechar a janela mantém o túnel.
- Pedir elevação (admin) só ao conectar/desconectar.
- Exportar log sem dados pessoais.

**v1.0**
- Login com conta Proton (modo B), incluindo 2FA e CAPTCHA em janela isolada.
- Escolha de servidor/país com ping, filtro "só plano grátis".
- Kill switch do Discord.
- Atualização automática em segundo plano.
- Idiomas: português (BR) e inglês.

**v2+**
- Lista de apps customizável (qualquer app, não só Discord).
- Linux (namespace de rede com WireGuard dedicado) e macOS.
- Outros provedores de WireGuard.

## 6. Design e UX

Objetivo: parecer um app de consumo, não uma ferramenta de rede.

- **Tela única principal:** logo do app, um botão grande de conectar, estado em destaque (cor + animação sutil), país/servidor atual e IP de saída.
- **Telas secundárias:** Servidores, Conta, Configurações (idioma, iniciar com o Windows, kill switch), Diagnóstico/Logs.
- **Tema escuro por padrão**, tema claro opcional; acessibilidade (contraste, foco de teclado, tamanhos de fonte).
- **Direção escolhida: A · Orbe.** Tema escuro, botão circular grande no centro com brilho violeta, status em destaque, três cartões de estatística (IP do Discord, latência, tempo conectado) e um painel lateral com "Quem usa o túnel" e o servidor atual. Os mockups em HTML/CSS servem de ponto de partida para a UI real.

## 7. Stack proposta

| Camada | Escolha | Por quê |
|---|---|---|
| UI | **Tauri 2 + React + TypeScript + Tailwind** | Leve (sem Electron), liberdade total de design; mesma stack do TunnlTo |
| Core | **Rust** (dentro do Tauri) | Acesso seguro a processos, serviços e criptografia |
| Túnel | **WireSock Secure Connect / SDK** | Único caminho maduro para split tunnel por app no Windows |
| Login Proton | Sidecar separado + WebView2 | Isola o fluxo de autenticação e o CAPTCHA |
| Instalador | MSI/NSIS (Tauri bundler) + portátil ZIP | Instalação por usuário |
| CI | GitHub Actions | Build, testes e release |

**Decisão: Tauri 2 + React + TypeScript + Tailwind.** O mockup A já é HTML/CSS, então vira a base da interface; o brilho e as animações do orbe são simples na web e trabalhosos em WPF. A parte em Rust fica pequena (iniciar o WireSock, reiniciar o Discord, guardar o perfil com segurança). Alternativa descartada: .NET + WPF, como o Brisa.

## 8. Segurança e privacidade

- Nunca gravar senha nem código 2FA. Guardar só sessão/tokens, criptografados com DPAPI.
- Nada é enviado a servidores do projeto. Sem telemetria.
- Logs sanitizados (sem e-mail, caminhos, IPs).
- Verificação de integridade do instalador (SHA-256) e dependências baixadas.
- Elevação mínima: o app abre sem admin; só as operações de rede pedem permissão.
- Política de contribuição: nunca postar senhas, perfis VPN ou sessões em Issues.

## 9. Riscos e decisões em aberto

| Risco | Mitigação |
|---|---|
| **Licença do WireSock**: gratuito para uso pessoal, educacional e sem fins lucrativos | Ler a licença antes de redistribuir o instalador; baixar o SDK na primeira execução em vez de empacotar |
| **Licença do código de referência**: Brisa e GoLiveBypass são GPL-3.0 | **Decisão: o projeto usa GPL-3.0.** Assim é permitido consultar e reaproveitar código deles, mantendo os avisos de copyright originais e o código aberto |
| **API do Proton não é pública para terceiros** | Começar pelo import de `.conf`; modo B atrás de uma interface trocável; avisar no README |
| **Termos do Proton e do Discord** | Ler os termos; deixar claro que o projeto não tem afiliação com nenhum deles |
| **Instalador sem assinatura** → alerta do SmartScreen | Documentar; avaliar certificado depois |
| **Conflito com outro túnel WireSock ativo** | Detectar e avisar antes de conectar |
| **Discord muda nomes de executáveis/atualizador** | Lista de executáveis configurável e testes por versão |

## 10. Roadmap

| Marco | Entrega |
|---|---|
| **M0** — Fundação | Criar repo (stack e licença já decididas: Tauri 2 e GPL-3.0), CI, UI do tema A em React |
| **M1** — Túnel | Importar `.conf` + conectar/desconectar com WireSock + só Discord |
| **M2** — Design | UI final, bandeja, estados, i18n (PT/EN) |
| **M3** — Robustez | Kill switch, limpeza garantida, diagnóstico, logs sanitizados |
| **M4** — Login Proton | Modo B com 2FA/CAPTCHA, seleção de servidor |
| **M5** — Release | Instalador, atualização automática, documentação, v1.0 |

## 11. Estrutura sugerida do repositório

```
umbra/
├─ src/                 # UI (React + TS)
├─ src-tauri/           # core em Rust
├─ tools/proton-auth/   # sidecar de login (modo B)
├─ tests/
├─ docs/                # instalação, privacidade, desenvolvimento, release
├─ scripts/             # verificação de instalador (PowerShell)
├─ .github/workflows/
├─ README.md / README.en.md
├─ LICENSE
├─ THIRD-PARTY-NOTICES.md
└─ ESCOPO.md
```

## 12. Aviso legal (para o README)

Projeto independente, sem afiliação com Discord, Proton ou WireSock. Fornecido sem garantia. Use com sua própria conta e respeitando os termos de cada serviço.
