# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e versionamento
[SemVer](https://semver.org/lang/pt-BR/).

## [Não lançado]

## [0.1.3] - 2026-12-03

### Adicionado

- Botão **Instalar o WireSock** na tela inicial: instala o WireSock Secure Connect SDK pelo `winget`
  depois de a pessoa aceitar a licença, sem precisar abrir o terminal. O download manual continua
  como alternativa.

### Corrigido

- O link de download manual agora abre a página do WireSock Secure Connect SDK, e não a do aplicativo
  gráfico, que não traz o `wiresock-client.exe`.

## [0.1.2] - 2026-12-03

### Alterado

- Aviso de WireSock ausente agora cita o `wiresock-client.exe` e o comando `winget` do pacote *WireSock Secure Connect SDK*;
  README ganhou seção de solução de problemas para instalações sem esse arquivo.

## [0.1.1] - 2026-12-03

### Documentação

- README: passo a passo para gerar o `.conf` do Proton e escolher o país do servidor.

### Corrigido

- O WireSock Secure Connect 3.x instala o `wiresock-client.exe` em `Program Files\WireSock Secure Connect\sdk`;
  o Umbra agora o encontra aí (e continua achando a instalação antiga em `WireSock VPN Client\bin`).

## [0.1.0] - 2026-12-02

Primeira versão de testes.

### Adicionado

- Importação do `.conf` WireGuard do Proton, com validação estrita (recusa `PostUp`/`PreUp`/
  `PostDown`/`PreDown`, chaves inválidas e opções desconhecidas).
- Túnel só do Discord (estável, PTB e Canary) via WireSock `AllowedApps`, com reinício
  automático do Discord ao conectar e desconectar.
- Perfil criptografado no disco com DPAPI; configuração temporária apagada ao desconectar,
  em falhas e na abertura seguinte.
- Interface do tema "Orbe": início, perfil do Proton e diagnóstico com log sem dados sensíveis.
- Ícone na bandeja; fechar a janela esconde o app e "Sair" desconecta.
- CI (testes, lint, build, instalador Windows) e release por tag.

[Não lançado]: https://github.com/Guilin-Git/umbra/compare/v0.1.3...HEAD
[0.1.3]: https://github.com/Guilin-Git/umbra/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/Guilin-Git/umbra/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/Guilin-Git/umbra/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/Guilin-Git/umbra/releases/tag/v0.1.0
