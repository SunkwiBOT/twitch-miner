<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logo do Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Experimente a demo</a></h3>

<p align="center">
  <strong>Farma Drops, insígnias e pontos do canal da Twitch em quantas contas você quiser, sem navegador e sem nenhuma aba da Twitch aberta.</strong><br>
  Um app para desktop no Linux, Windows e macOS, ou o mesmo painel web no Docker, em um NAS, em um Raspberry Pi ou no Home Assistant, <strong>a partir de cerca de 50 MB de RAM</strong> em um servidor.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Última versão"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Downloads"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plataformas: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Imagem Docker para amd64 e arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="App do Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Licença AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visualizações">
</p>

<p align="center">
  <a href="#download"><strong>Baixar</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Experimente a demo</a> •
  <a href="../wiki/README.md">Documentação</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Reportar um bug</a>
</p>

<p align="center"><sub>
  <a href="../../README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es-ES.md">Español&nbsp;(España)</a> ·
  <a href="README.es-419.md">Español&nbsp;(Latinoamérica)</a> ·
  <a href="README.pt-PT.md">Português&nbsp;(Portugal)</a> ·
  <strong>Português&nbsp;(Brasil)</strong> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.nl.md">Nederlands</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.uk.md">Українська</a> ·
  <a href="README.cs.md">Čeština</a> ·
  <a href="README.hu.md">Magyar</a> ·
  <a href="README.ro.md">Română</a> ·
  <a href="README.bg.md">Български</a> ·
  <a href="README.el.md">Ελληνικά</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.da.md">Dansk</a> ·
  <a href="README.nb.md">Norsk&nbsp;bokmål</a> ·
  <a href="README.fi.md">Suomi</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.vi.md">Tiếng&nbsp;Việt</a> ·
  <a href="README.id.md">Bahasa&nbsp;Indonesia</a>
</sub></p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Apresentação em vídeo do Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**De qual eu preciso?**

| App | Integração |
|---|---|
| Executa o Twitch Miner na máquina do Home Assistant. Precisa do Home Assistant OS. | Mostra e controla o Twitch Miner no Home Assistant, onde quer que ele esteja rodando: no app, no Docker, em um NAS ou em outro computador. |
| [![App Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integração Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Os dois funcionam juntos: o app executa o Twitch Miner e a integração leva as contas dele para os seus painéis e automações.

## Recursos

<table>
<tr><th>Recurso</th><th width="346">Em ação</th></tr>
<tr>
<td><strong>Várias contas, um só app</strong><br>Cada conta farma o que os seus interruptores deixam ligado: Drops, insígnias, pontos do canal. A Visão geral dela mostra o que ela assiste agora, o que vem depois e por quê. A página Início mostra a campanha que cada conta farma, suas datas e sua barra de progresso.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Três contas farmando ao mesmo tempo, na página Início"></a></td>
</tr>
<tr>
<td><strong>O que farmar, em ordem</strong><br>Uma lista de farm por conta: categorias prioritárias, jogos da Steam que você tem, inscrição obrigatória, insígnias e missões, itens no jogo, emotes, categorias vinculadas e não vinculadas. Arraste as linhas, desative uma, mantenha só as suas campanhas fixadas. As categorias não vinculadas podem se limitar às suas categorias prioritárias. A barra de uma campanha tem um trecho por recompensa: aponte para um para ver seus minutos e seu estado.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="A ordem de farm: uma campanha movida, uma categoria adicionada e, depois, uma campanha farmada primeiro"></a></td>
</tr>
<tr>
<td><strong>Seus jogos da Steam primeiro</strong><br>Vincule suas contas da Steam no ttv-alerts.com, ou informe sua própria chave da Steam Web API: as campanhas dos jogos que você tem ganham uma linha própria na lista de farm, e você é avisado quando uma não pode mais ser concluída a tempo. A única conta da Steam vinculada é escolhida sozinha.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Uma conta da Steam e os jogos dela e, depois, a linha “Jogos da Steam que você tem”"></a></td>
</tr>
<tr>
<td><strong>Todas as campanhas e insígnias</strong><br>Todas as campanhas de Drops ativas e todas as insígnias globais do chat, em formato de calendário ou de cartões, com busca, filtros e a ficha de cada campanha. Cada campanha mostra suas datas de início e fim e o tempo restante; uma recompensa, quantas inscrições ela exige.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="A página Drops & insígnias em formato de calendário, os cartões e, depois, a ficha de uma campanha"></a></td>
</tr>
<tr>
<td><strong>Insígnias e missões (beta)</strong><br>Drops de insígnias, missões da Twitch, evoluções e insígnias da Retrospectiva, farmados na sua ordem; a coleção de insígnias de cada conta.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Todas as insígnias, a coleção de insígnias de uma conta e, depois, a lista de farm dela"></a></td>
</tr>
<tr>
<td><strong>Insígnias de criador (beta)</strong><br>As insígnias que os canais dão a quem assiste durante um evento, farmadas nos canais da sua lista e nos que você segue assim que você ativar. Cada insígnia só pode ser vista e usada no canal do seu criador, não em toda a Twitch. As insígnias de inscrito e de Bits de um canal também são mostradas, com o seu progresso.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="As insígnias de criador dos canais de uma conta e, depois, as outras insígnias de um canal"></a></td>
</tr>
<tr>
<td><strong>Inventário e resgates</strong><br>Recompensas para resgatar, aguardando a vinculação da conta da editora, e resgatadas: “Resgatar tudo”, ou resgatadas automaticamente.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="O inventário da Twitch e “Resgatar tudo”"></a></td>
</tr>
<tr>
<td><strong>Exclusões, lado a lado</strong><br>Ignore uma campanha, um Drop ou uma insígnia, exclua uma categoria ou uma palavra, separadamente para Drops, insígnias ou pontos do canal; uma campanha deixada de fora diz por quê. Um canal pode ficar de fora de tudo.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Uma categoria e uma palavra excluídas e, depois, um lado desativado"></a></td>
</tr>
<tr>
<td><strong>Seus canais</strong><br>Adicione-os pela busca da Twitch, edite vários de uma vez, importe uma lista, a de outra conta ou os canais seguidos; uma ordem de visualização e uma meta por canal. “Trocar” deixa o canal assistido, por um tempo ou para sempre.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Um canal adicionado pela busca da Twitch"></a></td>
</tr>
<tr>
<td><strong>Pontos do canal</strong><br>Baús de bônus, raids, momentos, sequências, presença no chat; 3 lives ao mesmo tempo enquanto um Drop é farmado. Uma sequência é salva depois de uma live perdida.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Um canal da lista, assistido para um Drop e pelos pontos do canal dele"></a></td>
</tr>
<tr>
<td><strong>Palpites</strong><br>Aposte com uma estratégia ou com a sua própria tabela de apostas, em um horário fixo ou assim que as suas condições forem cumpridas, ou no resultado cujo título você escolher. O efeito da sua própria aposta na odd é levado em conta, e um limite de perdas para as apostas em um canal. As estratégias virtuais testam outras configurações sem gastar seus pontos do canal, e um histórico detalhado guarda cada palpite. Desativado por padrão.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="As estratégias de aposta, uma nova criada a partir de uma tabela de apostas e, depois, o histórico das apostas"></a></td>
</tr>
<tr>
<td><strong>Spam de pontos do canal</strong><br>Resgate uma recompensa personalizada de um canal até 25 vezes seguidas, cada rajada no Diário.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Uma recompensa resgatada 10 vezes, chegando ao chat do canal"></a></td>
</tr>
<tr>
<td><strong>Aplicar a outras contas</strong><br>Uma alteração feita em uma conta, repetida nas contas que você marcar, sem mexer em mais nada. Copie de uma vez as configurações de outra conta, ou exporte para um arquivo as contas e as configurações que você escolher.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Uma configuração alterada e, depois, aplicada a duas outras contas"></a></td>
</tr>
<tr>
<td><strong>Diário</strong><br>Cada evento, cada requisição e, se você quiser, cada palpite, filtrados por conta, nível e tipo, exportados em CSV ou JSON. Uma mensagem de erro diz o que está acontecendo e leva aos detalhes.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Os registros técnicos do Diário, filtrados e, depois, copiados"></a></td>
</tr>
<tr>
<td><strong>Estatísticas</strong><br>Pontos do canal, Drops, tempo assistido e palpites em 7, 30 ou 90 dias, e a curva de pontos de cada canal.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="As Estatísticas em 30 dias e, depois, a curva de pontos de um canal"></a></td>
</tr>
<tr>
<td><strong>Suas estatísticas no ttv-alerts.com</strong><br>Opcional: minutos assistidos, pontos ganhos e Drops resgatados hora a hora, visíveis à distância, e o status ao vivo do Twitch Miner no seu celular, PC e extensão. O Twitch Miner envia o que cada conta está fazendo (seu estado, o que ela assiste, o progresso das suas campanhas e seus problemas) a cada 15 minutos, e antes quando uma conta é pausada ou tem um problema. Lá ele aparece com o nome definido em “Nome exibido no Twitch Alerts”, nunca com o nome do computador.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="A conta ttv-alerts.com nas configurações do app e, depois, “Sincronizar com o Twitch Alerts” de uma conta"></a></td>
</tr>
<tr>
<td><strong>Notificações</strong><br>Discord, Telegram, ntfy e webhooks: mensagens normais, compactas ou suas, com uma prévia ao vivo e menção de um cargo ou membro do Discord, por conta e em um idioma próprio. Um resumo do dia chega como imagem ou como texto.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Os formatos de mensagem: normal, compacto ou personalizado"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Um app com o painel na barra lateral do Home Assistant, e uma integração com os sensores, eventos e ações de cada conta. Com a integração, a barra lateral mostra o ícone do próprio Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="O Twitch Miner na barra lateral do Home Assistant"></a></td>
</tr>
<tr>
<td><strong>API local e acesso remoto</strong><br>Tokens com permissões próprias, webhooks assinados e um fluxo de eventos ao vivo; o painel no seu celular pelo Cloudflare Quick Tunnel ou pelo Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Acesso remoto aberto por um Cloudflare Quick Tunnel, com o endereço e o QR code dele"></a></td>
</tr>
<tr>
<td><strong>Desktop ou servidor</strong><br>Linux, Windows e macOS, ou Docker, um NAS, um Raspberry Pi ou systemd: o mesmo painel, cerca de 80 MB de memória com 5 contas. O computador fica acordado enquanto uma conta farma; em um servidor, você escolhe a senha no navegador.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="O app para desktop e o painel do Docker, cada um oferecendo a sua atualização"></a></td>
</tr>
<tr>
<td><strong>Seguro por padrão</strong><br>Nada de senha da Twitch, sessões criptografadas no disco, uma senha do app opcional, atualizações assinadas instaladas quando você quiser.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Uma senha do app definida, o app bloqueado e, depois, desbloqueado"></a></td>
</tr>
<tr>
<td><strong>29 idiomas</strong><br>Temas claro e escuro, um ícone na bandeja, notificações da área de trabalho; cada página lembra como você a deixou. Um tamanho da interface de 80 a 150 % no app para desktop.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Idiomas, temas claro e escuro, uma notificação da área de trabalho e a inicialização com o sistema"></a></td>
</tr>
</table>

> [!NOTE]
> Fazer login em uma conta [ttv-alerts.com](https://ttv-alerts.com), em
> **Configurações do app › Twitch Alerts › Conta do Twitch Alerts**, é opcional: isso traz o
> catálogo de Drops a cada 2 minutos e suas estatísticas no ttv-alerts.com. O que o app envia,
> e quando: [Segurança e privacidade](../wiki/security-and-privacy.md).

## <a name="download"></a>Download

| Windows | macOS | Linux | Servidor |
|---|---|---|---|
| [Instalador](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portátil](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [instalador](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portátil](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Imagem de disco](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 ou mais recente, Intel e Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Servidor Linux](../wiki/linux-server.md)<br><sub>amd64 e arm64</sub> |

<details>
<summary><strong>macOS</strong>: a primeira abertura</summary>

O build para macOS não é notarizado: na primeira vez, abra o app e depois vá em
**Ajustes do Sistema › Privacidade e Segurança** e clique em **Abrir Mesmo Assim**. Comandos do
terminal, pastas de dados e desinstalação: [Instalação](../wiki/install.md).

</details>

<details>
<summary><a name="docker"></a><strong>Docker</strong>: <code>compose.yaml</code></summary>

```yaml
services:
  miner:
    image: ghcr.io/sunkwibot/twitch-miner:latest
    pull_policy: always
    restart: unless-stopped
    ports: ["8080:8080"]
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, depois abra <http://localhost:8080> logo em seguida: a primeira pessoa que o abre escolhe a senha.
Todas as variáveis, HTTPS atrás de um proxy reverso, login único e guias para NAS:
[Docker](../wiki/docker.md).

</details>

## Documentação

| | |
|---|---|
| **Primeiros passos** | [Instalação](../wiki/install.md) · [Adicionar uma conta](../wiki/add-an-account.md) · [No celular](../wiki/phone.md) · [Atualização](../wiki/update.md) |
| **Farmar** | [Drops & insígnias](../wiki/drops-and-badges.md) · [Pontos do canal](../wiki/channel-points.md) · [Diário & estatísticas](../wiki/journal-and-statistics.md) · [Notificações](../wiki/notifications.md) · [Conta do Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Rodar em um servidor** | [Docker](../wiki/docker.md) · [Proxy reverso & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Servidor Linux](../wiki/linux-server.md) |
| **Scripts** | [API local & acesso remoto](../wiki/local-api-and-remote-access.md) · [Compilar a partir do código-fonte](../wiki/build-from-source.md) |
| **Ajuda** | [Perguntas frequentes](../wiki/faq.md) · [Como funciona](../wiki/how-it-works.md) · [Segurança e privacidade](../wiki/security-and-privacy.md) · [Comparação](../wiki/comparison.md) |

> [!WARNING]
> Este projeto não tem vínculo com a Twitch. Automatizar uma conta pode violar os termos
> da Twitch ou as regras de uma campanha.

Pela equipe por trás do [**Twitch Alerts 🔔**](https://ttv-alerts.com) e do
[**Kick Alerts 🔔**](https://kick-alerts.com), os bots do Discord que anunciam lives e
campanhas de Drops. [AGPL-3.0](../../LICENSE). Inspirado no [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
no [Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
e nos forks deles.
