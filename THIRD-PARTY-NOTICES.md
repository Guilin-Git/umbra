# Avisos de terceiros

O Umbra **não inclui nem redistribui** o WireSock. Quando você pede, o botão *Instalar o WireSock*
só chama o `winget`, que baixa o pacote oficial `NTKERNEL.WireSockVPNClientCLI` do fornecedor depois de você
aceitar a licença deles. Ele chama o `wiresock-client.exe` que você
instalou. O WireSock Secure Connect (antigo WireSock VPN Client) é de [NTKERNEL](https://www.wiresock.net/) e tem licença
própria (gratuito para uso pessoal e não comercial).

Referência de ideias: [Brisa](https://github.com/insxnsive/brisa) e projetos similares
(licenças GPL). Nenhum código de terceiros foi copiado sem manter seus avisos de licença.

Dependências de código aberto (Tauri, React, Tailwind CSS, Inter e Space Grotesk via
Fontsource, entre outras) mantêm suas licenças originais; veja `Cargo.lock` e `pnpm-lock.yaml`
para a lista completa.

"Discord" e "Proton" são marcas de seus respectivos donos. Este projeto não é afiliado nem
endossado por eles.
