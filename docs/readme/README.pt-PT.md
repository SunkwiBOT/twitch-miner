<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logótipo do Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Experimente a demo</a></h3>

<p align="center">
  <strong>Farme Drops, emblemas e pontos do canal da Twitch em quantas contas quiser, sem navegador nem separador da Twitch aberto.</strong><br>
  Uma app para computador para Linux, Windows e macOS, ou o mesmo painel web em Docker, num NAS, num Raspberry Pi ou no Home Assistant, <strong>a partir de cerca de 50 MB de RAM</strong> num servidor.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Versão mais recente"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Transferências"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plataformas: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Imagem Docker para amd64 e arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="App para Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Licença AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visualizações">
</p>

<p align="center">
  <a href="#download"><strong>Transferir</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Experimente a demo</a> •
  <a href="../wiki/README.md">Documentação</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Reportar um erro</a>
</p>

<p align="center"><sub>
  <a href="../../README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es-ES.md">Español&nbsp;(España)</a> ·
  <a href="README.es-419.md">Español&nbsp;(Latinoamérica)</a> ·
  <strong>Português&nbsp;(Portugal)</strong> ·
  <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a> ·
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

**De qual preciso?**

| App | Integração |
|---|---|
| Executa o Twitch Miner na máquina do Home Assistant. Precisa do Home Assistant OS. | Mostra e controla o Twitch Miner no Home Assistant, onde quer que ele esteja a ser executado: na app, no Docker, num NAS ou noutro computador. |
| [![App Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integração Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Funcionam em conjunto: a app executa o Twitch Miner e a integração leva as contas dele para os seus painéis e automações.

## Funcionalidades

<table>
<tr><th>Funcionalidade</th><th width="346">Em ação</th></tr>
<tr>
<td><strong>Muitas contas, uma só app</strong><br>Cada conta farma o que os seus interruptores deixam ligado: Drops, emblemas, pontos do canal. A sua Visão geral mostra o que está a ver agora, o que vem a seguir e porquê. A página Início mostra a campanha que cada conta farma, as suas datas e a sua barra de progresso.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Três contas a farmar ao mesmo tempo, na página Início"></a></td>
</tr>
<tr>
<td><strong>O que farmar, por ordem</strong><br>Uma lista de farm por conta: categorias prioritárias, jogos Steam que possui, subscrição obrigatória, emblemas e missões, objetos no jogo, emotes, categorias associadas e não associadas. Arraste as linhas, desative uma delas, mantenha só as campanhas que afixou. As categorias não associadas podem limitar-se às suas categorias prioritárias. A barra de uma campanha tem um troço por recompensa: aponte para um para ver os seus minutos e o seu estado.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="A ordem de farm: uma campanha movida, uma categoria adicionada e, depois, uma campanha farmada primeiro"></a></td>
</tr>
<tr>
<td><strong>Os seus jogos Steam primeiro</strong><br>Associe as suas contas Steam no ttv-alerts.com, ou introduza a sua própria chave da Steam Web API: as campanhas dos jogos que possui têm a sua própria linha na lista de farm, e é avisado quando uma já não pode terminar a tempo. A única conta Steam associada é escolhida automaticamente.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Uma conta Steam e os seus jogos e, depois, a linha «Jogos Steam que possui»"></a></td>
</tr>
<tr>
<td><strong>Todas as campanhas e emblemas</strong><br>Todas as campanhas de Drops em curso e todos os emblemas globais do chat, em calendário ou em cartões, com pesquisa, filtros e a ficha de cada campanha. Cada campanha mostra as datas de início e de fim e o tempo restante; uma recompensa, quantas subscrições exige.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="A página Drops & emblemas em calendário, os cartões e, depois, a ficha de uma campanha"></a></td>
</tr>
<tr>
<td><strong>Emblemas e missões (beta)</strong><br>Drops de emblemas, missões da Twitch, evoluções e emblemas Recap, farmados pela sua ordem; a coleção de emblemas de cada conta.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Todos os emblemas, a coleção de emblemas de uma conta e, depois, a sua lista de farm"></a></td>
</tr>
<tr>
<td><strong>Emblemas de criador (beta)</strong><br>Os emblemas que os canais dão a quem os vê durante um evento, farmados nos canais da sua lista e nos que segue assim que o ativar. Cada emblema só pode ser visto e usado no canal do seu criador, não em toda a Twitch. Os emblemas de subscritor e de Bits de um canal também são mostrados, com o seu progresso.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Os emblemas de criador dos canais de uma conta e, depois, os outros emblemas de um canal"></a></td>
</tr>
<tr>
<td><strong>Inventário e reclamações</strong><br>Recompensas por reclamar, à espera da associação da conta da editora, e reclamadas: «Reclamar tudo», ou reclamadas automaticamente.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="O inventário da Twitch e «Reclamar tudo»"></a></td>
</tr>
<tr>
<td><strong>Exclusões, lado a lado</strong><br>Ignore uma campanha, um Drop ou um emblema, exclua uma categoria ou uma palavra, para os Drops, os emblemas ou os pontos do canal em separado; uma campanha deixada de fora indica o motivo. Um canal pode ficar de fora de tudo.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Uma categoria e uma palavra excluídas e, depois, um lado desativado"></a></td>
</tr>
<tr>
<td><strong>Os seus canais</strong><br>Adicione-os através da pesquisa da Twitch, edite vários de uma vez, importe uma lista, a de outra conta ou os canais seguidos; uma ordem de visualização e um objetivo por canal. «Mudar» deixa o canal visto, por algum tempo ou para sempre.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Um canal adicionado através da pesquisa da Twitch"></a></td>
</tr>
<tr>
<td><strong>Pontos do canal</strong><br>Baús de bónus, raids, momentos, sequências de visualização, presença no chat; 3 diretos em simultâneo enquanto um Drop é farmado. Uma sequência de visualização é salva após uma transmissão perdida.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Um canal da lista visto para um Drop e pelos seus pontos do canal"></a></td>
</tr>
<tr>
<td><strong>Previsões</strong><br>Aposte com uma estratégia ou com a sua própria tabela de apostas, a uma hora fixa ou assim que as suas condições se cumpram, ou no resultado cujo título escolher. O efeito da sua própria aposta na cota é tido em conta, e um limite de perdas para as apostas num canal. As estratégias virtuais experimentam outras definições sem gastar os seus pontos do canal, e um histórico detalhado guarda cada previsão. Desativado por predefinição.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="As estratégias de aposta, uma nova criada a partir de uma tabela de apostas e, depois, o histórico das apostas"></a></td>
</tr>
<tr>
<td><strong>Spam de pontos do canal</strong><br>Resgate uma recompensa personalizada de um canal até 25 vezes seguidas, cada rajada no Diário.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Uma recompensa resgatada 10 vezes, a chegar ao chat do canal"></a></td>
</tr>
<tr>
<td><strong>Aplicar a outras contas</strong><br>Uma alteração feita numa conta, repetida nas contas que assinalar, sem tocar em mais nada. Copie de uma só vez as definições de outra conta, ou exporte para um ficheiro as contas e as definições que escolher.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Uma definição alterada e, depois, aplicada a outras duas contas"></a></td>
</tr>
<tr>
<td><strong>Diário</strong><br>Cada evento, cada pedido e, se quiser, cada previsão, filtrados por conta, nível e tipo, exportados em CSV ou JSON. Uma mensagem de erro diz o que se passa e leva aos seus detalhes.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Os registos técnicos do Diário, filtrados e, depois, copiados"></a></td>
</tr>
<tr>
<td><strong>Estatísticas</strong><br>Pontos do canal, Drops, tempo de visualização e previsões em 7, 30 ou 90 dias, e a curva de pontos de cada canal.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="As Estatísticas em 30 dias e, depois, a curva de pontos de um canal"></a></td>
</tr>
<tr>
<td><strong>As suas estatísticas no ttv-alerts.com</strong><br>Opcional: minutos vistos, pontos ganhos e Drops reclamados hora a hora, consultáveis à distância, e o estado em direto do Twitch Miner no telemóvel, no PC e na extensão. O Twitch Miner envia o que cada conta está a fazer (o seu estado, o que vê, o progresso das suas campanhas e os seus problemas) a cada 15 minutos, e antes quando uma conta é colocada em pausa ou tem um problema. Aí aparece com o nome definido em «Nome apresentado no Twitch Alerts», nunca com o nome do computador.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="A conta ttv-alerts.com nas definições da aplicação e, depois, «Sincronizar com o Twitch Alerts» de uma conta"></a></td>
</tr>
<tr>
<td><strong>Notificações</strong><br>Discord, Telegram, ntfy e webhooks: mensagens normais, compactas ou suas, com pré-visualização em direto e menção de um cargo ou de um membro do Discord, por conta e num idioma próprio. Um resumo do dia chega como imagem ou como texto.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Os formatos das mensagens: normal, compacto ou personalizado"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Uma app com o painel na barra lateral do Home Assistant, e uma integração com os sensores, eventos e ações de cada conta. Com a integração, a barra lateral mostra o ícone do próprio Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="O Twitch Miner na barra lateral do Home Assistant"></a></td>
</tr>
<tr>
<td><strong>API local e acesso remoto</strong><br>Tokens com permissões próprias, webhooks assinados e um fluxo de eventos em direto; o painel no seu telemóvel através do Cloudflare Quick Tunnel ou do Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="O acesso remoto aberto através de um Cloudflare Quick Tunnel, com o seu endereço e código QR"></a></td>
</tr>
<tr>
<td><strong>Computador ou servidor</strong><br>Linux, Windows e macOS, ou Docker, um NAS, um Raspberry Pi ou systemd: o mesmo painel, cerca de 80 MB de memória com 5 contas. O computador fica acordado enquanto uma conta farma; num servidor, escolhe a palavra-passe no navegador.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="A app para computador e o painel do Docker, cada um a propor a sua atualização"></a></td>
</tr>
<tr>
<td><strong>Seguro por predefinição</strong><br>Sem palavra-passe da Twitch, sessões cifradas no disco, uma palavra-passe da app opcional, atualizações assinadas instaladas quando decidir.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Uma palavra-passe da app definida, a app bloqueada e, depois, desbloqueada"></a></td>
</tr>
<tr>
<td><strong>29 idiomas</strong><br>Temas claro e escuro, um ícone na área de notificação, notificações do ambiente de trabalho; cada página lembra-se de como a deixou. Um tamanho da interface de 80 a 150 % na aplicação de computador.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Idiomas, temas claro e escuro, uma notificação do ambiente de trabalho e o arranque com o sistema"></a></td>
</tr>
</table>

> [!NOTE]
> Iniciar sessão numa conta [ttv-alerts.com](https://ttv-alerts.com), em
> **Definições da aplicação › Twitch Alerts › Conta Twitch Alerts**, é opcional: traz o catálogo
> de Drops a cada 2 minutos e as suas estatísticas no ttv-alerts.com. O que a app envia, e quando:
> [Segurança e privacidade](../wiki/security-and-privacy.md).

## <a name="download"></a>Transferência

| Windows | macOS | Linux | Servidor |
|---|---|---|---|
| [Instalador](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portátil](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [instalador](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portátil](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Imagem de disco](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 ou posterior, Intel e Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Servidor Linux](../wiki/linux-server.md)<br><sub>amd64 e arm64</sub> |

<details>
<summary><strong>macOS</strong>: o primeiro arranque</summary>

A versão para macOS não está notarizada: da primeira vez, abra a app e, depois, vá a
**Definições do sistema › Privacidade e segurança** e clique em **Abrir mesmo assim**.
Comandos de terminal, pastas de dados e desinstalação: [Instalar](../wiki/install.md).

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

`docker compose up -d` e, depois, abra <http://localhost:8080> de imediato: a primeira pessoa que o abre escolhe a palavra-passe.
Todas as variáveis, HTTPS atrás de um proxy inverso, início de sessão único e guias para NAS:
[Docker](../wiki/docker.md).

</details>

## Documentação

| | |
|---|---|
| **Começar** | [Instalar](../wiki/install.md) · [Adicionar uma conta](../wiki/add-an-account.md) · [No telemóvel](../wiki/phone.md) · [Atualizar](../wiki/update.md) |
| **Farmar** | [Drops & emblemas](../wiki/drops-and-badges.md) · [Pontos do canal](../wiki/channel-points.md) · [Diário e estatísticas](../wiki/journal-and-statistics.md) · [Notificações](../wiki/notifications.md) · [Conta Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Executar num servidor** | [Docker](../wiki/docker.md) · [Proxy inverso e SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Servidor Linux](../wiki/linux-server.md) |
| **Scripts** | [API local e acesso remoto](../wiki/local-api-and-remote-access.md) · [Compilar a partir do código-fonte](../wiki/build-from-source.md) |
| **Ajuda** | [Perguntas frequentes](../wiki/faq.md) · [Como funciona](../wiki/how-it-works.md) · [Segurança e privacidade](../wiki/security-and-privacy.md) · [Comparação](../wiki/comparison.md) |

> [!WARNING]
> Este projeto não está afiliado à Twitch. Automatizar uma conta pode violar os termos da
> Twitch ou as regras de uma campanha.

Pela equipa por trás do [**Twitch Alerts 🔔**](https://ttv-alerts.com) e do
[**Kick Alerts 🔔**](https://kick-alerts.com), os bots do Discord que anunciam diretos e
campanhas de Drops. [AGPL-3.0](../../LICENSE). Inspirado no [TwitchDropsMiner do DevilXD](https://github.com/DevilXD/TwitchDropsMiner),
no [Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
e nos seus forks.
