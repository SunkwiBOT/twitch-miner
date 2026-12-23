<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Logótipo do Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Farme Drops, emblemas e pontos do canal da Twitch em quantas contas quiser, sem navegador nem separador da Twitch aberto.</strong><br>
  Uma app para computador para Linux, Windows e macOS, ou o mesmo painel web em Docker, num NAS, num Raspberry Pi ou no Home Assistant.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Versão mais recente"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Transferências"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plataformas: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Imagem Docker para amd64 e arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="App para Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="Licença MIT"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visualizações">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Adicionar o repositório à sua instância do Home Assistant"></a>
</p>

<p align="center">
  <a href="#download"><strong>Transferir</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Experimente a demo</a> •
  <a href="../wiki/README.md">Documentação</a> •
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
  <img src="../media/en/presentation.avif" alt="Apresentação em vídeo do Twitch Miner">
</p>

## Funcionalidades

| Funcionalidade | Em ação |
|---|---|
| **Muitas contas, uma só app**<br>Cada conta farma o que os seus interruptores deixam ligado: Drops, emblemas, pontos do canal. A sua Visão geral mostra o que está a ver agora, o que vem a seguir e porquê. A página Início mostra a campanha que cada conta farma, as suas datas e a sua barra de progresso. | <img src="../media/en/accounts-mining.avif" width="320" alt="Três contas a farmar ao mesmo tempo, na página Início"> |
| **O que farmar, por ordem**<br>Uma lista de farm por conta: categorias prioritárias, jogos Steam que possui, subscrição obrigatória, emblemas e missões, objetos no jogo, emotes, categorias associadas e não associadas. Arraste as linhas, desative uma delas, mantenha só as campanhas que afixou. A barra de uma campanha tem um troço por recompensa: aponte para um para ver os seus minutos e o seu estado. | <img src="../media/en/drops-order.avif" width="320" alt="A ordem de farm: uma campanha movida, uma categoria adicionada e, depois, uma campanha farmada primeiro"> |
| **Os seus jogos Steam primeiro**<br>Associe as suas contas Steam no ttv-alerts.com, ou introduza a sua própria chave da Steam Web API: as campanhas dos jogos que possui têm a sua própria linha na lista de farm, e é avisado quando uma já não pode terminar a tempo. A única conta Steam associada é escolhida automaticamente. | <img src="../media/en/steam-games.avif" width="320" alt="Uma conta Steam e os seus jogos e, depois, a linha «Jogos Steam que possui»"> |
| **Todas as campanhas e emblemas**<br>Todas as campanhas de Drops em curso e todos os emblemas globais do chat, em calendário ou em cartões, com pesquisa, filtros e a ficha de cada campanha. Cada campanha mostra as datas de início e de fim e o tempo restante; uma recompensa, quantas subscrições exige. | <img src="../media/en/drops-catalogue.avif" width="320" alt="A página Drops & emblemas em calendário, os cartões e, depois, a ficha de uma campanha"> |
| **Emblemas e missões (beta)**<br>Drops de emblemas, missões da Twitch, evoluções e emblemas Recap, farmados pela sua ordem; a coleção de emblemas de cada conta. | <img src="../media/en/badges.avif" width="320" alt="Todos os emblemas, a coleção de emblemas de uma conta e, depois, a sua lista de farm"> |
| **Inventário e reclamações**<br>Recompensas por reclamar, à espera da associação da conta da editora, e reclamadas: «Reclamar tudo», ou reclamadas automaticamente. | <img src="../media/en/drops-inventory.avif" width="320" alt="O inventário da Twitch e «Reclamar tudo»"> |
| **Exclusões, lado a lado**<br>Ignore uma campanha, um Drop ou um emblema, exclua uma categoria ou uma palavra, para os Drops, os emblemas ou os pontos do canal em separado; uma campanha deixada de fora indica o motivo. | <img src="../media/en/exclusions.avif" width="320" alt="Uma categoria e uma palavra excluídas e, depois, um lado desativado"> |
| **Os seus canais**<br>Adicione-os através da pesquisa da Twitch, edite vários de uma vez, importe uma lista, a de outra conta ou os canais seguidos; uma ordem de visualização e um objetivo por canal. | <img src="../media/en/streamer-add.avif" width="320" alt="Um canal adicionado através da pesquisa da Twitch"> |
| **Pontos do canal**<br>Baús de bónus, raids, momentos, sequências de visualização, previsões, presença no chat; 3 diretos em simultâneo enquanto um Drop é farmado. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="Um canal da lista visto para um Drop e pelos seus pontos do canal"> |
| **Spam de pontos do canal**<br>Resgate uma recompensa personalizada de um canal até 25 vezes seguidas, cada rajada no Diário. | <img src="../media/en/spam-points.avif" width="320" alt="Uma recompensa resgatada 10 vezes, a chegar ao chat do canal"> |
| **Aplicar a outras contas**<br>Uma alteração feita numa conta, repetida nas contas que assinalar, sem tocar em mais nada. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="Uma definição alterada e, depois, aplicada a outras duas contas"> |
| **Diário**<br>Cada evento e cada pedido, filtrados por conta, nível e tipo, exportados em CSV ou JSON. | <img src="../media/en/journal-requests.avif" width="320" alt="Os registos técnicos do Diário, filtrados e, depois, copiados"> |
| **Estatísticas**<br>Pontos do canal, Drops, tempo de visualização e previsões em 7, 30 ou 90 dias, e a curva de pontos de cada canal. | <img src="../media/en/stats.avif" width="320" alt="As Estatísticas em 30 dias e, depois, a curva de pontos de um canal"> |
| **As suas estatísticas no ttv-alerts.com**<br>Opcional: minutos vistos, pontos ganhos e Drops reclamados hora a hora, consultáveis à distância, e o estado em direto do Twitch Miner no telemóvel, no PC e na extensão. O Twitch Miner envia o que cada conta está a fazer (o seu estado, o que vê, o progresso das suas campanhas e os seus problemas) a cada 15 minutos, e antes quando uma conta é colocada em pausa ou tem um problema. Aí aparece com o nome definido em «Nome apresentado no Twitch Alerts», nunca com o nome do computador. | <img src="../media/en/site-stats.avif" width="320" alt="A conta ttv-alerts.com nas definições da aplicação e, depois, «Sincronizar com o Twitch Alerts» de uma conta"> |
| **Notificações**<br>Discord, Telegram e webhooks: mensagens normais, compactas ou suas, com pré-visualização em direto, por conta e num idioma próprio. | <img src="../media/en/notifications.avif" width="320" alt="Os formatos das mensagens: normal, compacto ou personalizado"> |
| **Home Assistant**<br>Uma app com o painel na barra lateral do Home Assistant, e uma integração com os sensores, eventos e ações de cada conta. Com a integração, a barra lateral mostra o ícone do próprio Twitch Miner. | <img src="../media/en/home-assistant.avif" width="320" alt="O Twitch Miner na barra lateral do Home Assistant"> |
| **API local e acesso remoto**<br>Tokens com permissões próprias, webhooks assinados e um fluxo de eventos em direto; o painel no seu telemóvel através do Cloudflare Quick Tunnel ou do Tailscale. | <img src="../media/en/remote-access.avif" width="320" alt="O acesso remoto aberto através de um Cloudflare Quick Tunnel, com o seu endereço e código QR"> |
| **Computador ou servidor**<br>Linux, Windows e macOS, ou Docker, um NAS, um Raspberry Pi ou systemd: o mesmo painel, cerca de 3 MB de memória por conta. | <img src="../media/en/updates.avif" width="320" alt="A app para computador e o painel do Docker, cada um a propor a sua atualização"> |
| **Seguro por predefinição**<br>Sem palavra-passe da Twitch, sessões cifradas no disco, uma palavra-passe da app opcional, atualizações assinadas instaladas quando decidir. | <img src="../media/en/security-lock.avif" width="320" alt="Uma palavra-passe da app definida, a app bloqueada e, depois, desbloqueada"> |
| **29 idiomas**<br>Temas claro e escuro, um ícone na área de notificação, notificações do ambiente de trabalho; cada página lembra-se de como a deixou. Um tamanho da interface de 80 a 150 % na aplicação de computador. | <img src="../media/en/basics.avif" width="320" alt="Idiomas, temas claro e escuro, uma notificação do ambiente de trabalho e o arranque com o sistema"> |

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
    environment:
      MINER_PASSWORD: "change-me"   # obrigatório: a sua, com 12 caracteres ou mais
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d` e, depois, abra <http://localhost:8080> e introduza a palavra-passe. Todas as
variáveis, HTTPS atrás de um proxy inverso, início de sessão único e guias para NAS:
[Docker](../wiki/docker.md).

</details>

## Documentação

| | |
|---|---|
| **Começar** | [Instalar](../wiki/install.md) · [Adicionar uma conta](../wiki/add-an-account.md) · [Atualizar](../wiki/update.md) |
| **Farmar** | [Drops & emblemas](../wiki/drops-and-badges.md) · [Pontos do canal](../wiki/channel-points.md) · [Diário e estatísticas](../wiki/journal-and-statistics.md) · [Notificações](../wiki/notifications.md) · [Conta Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Executar num servidor** | [Docker](../wiki/docker.md) · [Proxy inverso e SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Servidor Linux](../wiki/linux-server.md) |
| **Scripts** | [API local e acesso remoto](../wiki/local-api-and-remote-access.md) · [Compilar a partir do código-fonte](../wiki/build-from-source.md) |
| **Ajuda** | [Perguntas frequentes](../wiki/faq.md) · [Como funciona](../wiki/how-it-works.md) · [Segurança e privacidade](../wiki/security-and-privacy.md) · [Comparação](../wiki/comparison.md) |

> [!WARNING]
> Este projeto não está afiliado à Twitch. Automatizar uma conta pode violar os termos da
> Twitch ou as regras de uma campanha.

Pela equipa por trás do [**Twitch Alerts 🔔**](https://ttv-alerts.com) e do
[**Kick Alerts 🔔**](https://kick-alerts.com), os bots do Discord que anunciam diretos e
campanhas de Drops. [MIT](../../LICENSE). Inspirado no [TwitchDropsMiner do DevilXD](https://github.com/DevilXD/TwitchDropsMiner),
no [Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
e nos seus forks.
