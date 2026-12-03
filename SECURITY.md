# Segurança

O Umbra manipula uma chave privada do WireGuard e roda com privilégios de administrador,
então levamos segurança a sério.

## O que o app faz (e não faz)

- Não tem telemetria nem faz requisições de rede próprias. A conexão é feita pelo WireSock.
- O perfil importado fica criptografado no disco (DPAPI do Windows, atrelado à sua conta).
- A configuração temporária usada pelo túnel é apagada ao desconectar, em caso de falha e na
  próxima abertura do app.
- Logs passam por um filtro que remove chaves, IPs, e-mails e nomes de usuário.
- Perfis com `PostUp`/`PreUp`/`PostDown`/`PreDown` (que executam comandos) são recusados.

## Reportar uma vulnerabilidade

Abra um [aviso privado de segurança](https://github.com/Guilin-Git/umbra/security/advisories/new)
no GitHub. Evite abrir issue pública com detalhes antes de haver correção.
