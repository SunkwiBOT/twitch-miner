<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Logo do Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Farma Drops, insígnias e pontos do canal da Twitch em quantas contas você quiser, sem navegador e sem nenhuma aba da Twitch aberta.</strong><br>
  Um app para desktop no Linux, Windows e macOS, ou o mesmo painel web no Docker, em um NAS, em um Raspberry Pi ou no Home Assistant.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Última versão"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Downloads"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plataformas: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Imagem Docker para amd64 e arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="App do Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="Licença MIT"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visualizações">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Adicionar o repositório à sua instância do Home Assistant"></a>
</p>

<p align="center">
  <a href="#download"><strong>Baixar</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Experimente a demo</a> •
  <a href="../wiki/README.md">Documentação</a> •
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
  <img src="../media/en/presentation.avif" alt="Apresentação em vídeo do Twitch Miner">
</p>

## Recursos

| Recurso | Em ação |
|---|---|
| **Várias contas, um só app**<br>Cada conta farma o que os seus interruptores deixam ligado: Drops, insígnias, pontos do canal. A Visão geral dela mostra o que ela assiste agora, o que vem depois e por quê. A página Início mostra a campanha que cada conta farma, suas datas e sua barra de progresso. | <img src="../media/en/accounts-mining.avif" width="320" alt="Três contas farmando ao mesmo tempo, na página Início"> |
| **O que farmar, em ordem**<br>Uma lista de farm por conta: categorias prioritárias, jogos da Steam que você tem, inscrição obrigatória, insígnias e missões, itens no jogo, emotes, categorias vinculadas e não vinculadas. Arraste as linhas, desative uma, mantenha só as suas campanhas fixadas. A barra de uma campanha tem um trecho por recompensa: aponte para um para ver seus minutos e seu estado. | <img src="../media/en/drops-order.avif" width="320" alt="A ordem de farm: uma campanha movida, uma categoria adicionada e, depois, uma campanha farmada primeiro"> |
| **Seus jogos da Steam primeiro**<br>Vincule suas contas da Steam no ttv-alerts.com, ou informe sua própria chave da Steam Web API: as campanhas dos jogos que você tem ganham uma linha própria na lista de farm, e você é avisado quando uma não pode mais ser concluída a tempo. A única conta da Steam vinculada é escolhida sozinha. | <img src="../media/en/steam-games.avif" width="320" alt="Uma conta da Steam e os jogos dela e, depois, a linha “Jogos da Steam que você tem”"> |
| **Todas as campanhas e insígnias**<br>Todas as campanhas de Drops ativas e todas as insígnias globais do chat, em formato de calendário ou de cartões, com busca, filtros e a ficha de cada campanha. Cada campanha mostra suas datas de início e fim e o tempo restante; uma recompensa, quantas inscrições ela exige. | <img src="../media/en/drops-catalogue.avif" width="320" alt="A página Drops & insígnias em formato de calendário, os cartões e, depois, a ficha de uma campanha"> |
| **Insígnias e missões (beta)**<br>Drops de insígnias, missões da Twitch, evoluções e insígnias da Retrospectiva, farmados na sua ordem; a coleção de insígnias de cada conta. | <img src="../media/en/badges.avif" width="320" alt="Todas as insígnias, a coleção de insígnias de uma conta e, depois, a lista de farm dela"> |
| **Inventário e resgates**<br>Recompensas para resgatar, aguardando a vinculação da conta da editora, e resgatadas: “Resgatar tudo”, ou resgatadas automaticamente. | <img src="../media/en/drops-inventory.avif" width="320" alt="O inventário da Twitch e “Resgatar tudo”"> |
| **Exclusões, lado a lado**<br>Ignore uma campanha, um Drop ou uma insígnia, exclua uma categoria ou uma palavra, separadamente para Drops, insígnias ou pontos do canal; uma campanha deixada de fora diz por quê. | <img src="../media/en/exclusions.avif" width="320" alt="Uma categoria e uma palavra excluídas e, depois, um lado desativado"> |
| **Seus canais**<br>Adicione-os pela busca da Twitch, edite vários de uma vez, importe uma lista, a de outra conta ou os canais seguidos; uma ordem de visualização e uma meta por canal. | <img src="../media/en/streamer-add.avif" width="320" alt="Um canal adicionado pela busca da Twitch"> |
| **Pontos do canal**<br>Baús de bônus, raids, momentos, sequências, palpites, presença no chat; 3 lives ao mesmo tempo enquanto um Drop é farmado. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="Um canal da lista, assistido para um Drop e pelos pontos do canal dele"> |
| **Spam de pontos do canal**<br>Resgate uma recompensa personalizada de um canal até 25 vezes seguidas, cada rajada no Diário. | <img src="../media/en/spam-points.avif" width="320" alt="Uma recompensa resgatada 10 vezes, chegando ao chat do canal"> |
| **Aplicar a outras contas**<br>Uma alteração feita em uma conta, repetida nas contas que você marcar, sem mexer em mais nada. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="Uma configuração alterada e, depois, aplicada a duas outras contas"> |
| **Diário**<br>Cada evento e cada requisição, filtrados por conta, nível e tipo, exportados em CSV ou JSON. | <img src="../media/en/journal-requests.avif" width="320" alt="Os registros técnicos do Diário, filtrados e, depois, copiados"> |
| **Estatísticas**<br>Pontos do canal, Drops, tempo assistido e palpites em 7, 30 ou 90 dias, e a curva de pontos de cada canal. | <img src="../media/en/stats.avif" width="320" alt="As Estatísticas em 30 dias e, depois, a curva de pontos de um canal"> |
| **Suas estatísticas no ttv-alerts.com**<br>Opcional: minutos assistidos, pontos ganhos e Drops resgatados hora a hora, visíveis à distância, e o status ao vivo do Twitch Miner no seu celular, PC e extensão. O Twitch Miner envia o que cada conta está fazendo (seu estado, o que ela assiste, o progresso das suas campanhas e seus problemas) a cada 15 minutos, e antes quando uma conta é pausada ou tem um problema. Lá ele aparece com o nome definido em “Nome exibido no Twitch Alerts”, nunca com o nome do computador. | <img src="../media/en/site-stats.avif" width="320" alt="A conta ttv-alerts.com nas configurações do app e, depois, “Sincronizar com o Twitch Alerts” de uma conta"> |
| **Notificações**<br>Discord, Telegram e webhooks: mensagens normais, compactas ou suas, com uma prévia ao vivo, por conta e em um idioma próprio. | <img src="../media/en/notifications.avif" width="320" alt="Os formatos de mensagem: normal, compacto ou personalizado"> |
| **Home Assistant**<br>Um app com o painel na barra lateral do Home Assistant, e uma integração com os sensores, eventos e ações de cada conta. Com a integração, a barra lateral mostra o ícone do próprio Twitch Miner. | <img src="../media/en/home-assistant.avif" width="320" alt="O Twitch Miner na barra lateral do Home Assistant"> |
| **API local e acesso remoto**<br>Tokens com permissões próprias, webhooks assinados e um fluxo de eventos ao vivo; o painel no seu celular pelo Cloudflare Quick Tunnel ou pelo Tailscale. | <img src="../media/en/remote-access.avif" width="320" alt="Acesso remoto aberto por um Cloudflare Quick Tunnel, com o endereço e o QR code dele"> |
| **Desktop ou servidor**<br>Linux, Windows e macOS, ou Docker, um NAS, um Raspberry Pi ou systemd: o mesmo painel, cerca de 3 MB de memória por conta. | <img src="../media/en/updates.avif" width="320" alt="O app para desktop e o painel do Docker, cada um oferecendo a sua atualização"> |
| **Seguro por padrão**<br>Nada de senha da Twitch, sessões criptografadas no disco, uma senha do app opcional, atualizações assinadas instaladas quando você quiser. | <img src="../media/en/security-lock.avif" width="320" alt="Uma senha do app definida, o app bloqueado e, depois, desbloqueado"> |
| **29 idiomas**<br>Temas claro e escuro, um ícone na bandeja, notificações da área de trabalho; cada página lembra como você a deixou. Um tamanho da interface de 80 a 150 % no app para desktop. | <img src="../media/en/basics.avif" width="320" alt="Idiomas, temas claro e escuro, uma notificação da área de trabalho e a inicialização com o sistema"> |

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
    environment:
      MINER_PASSWORD: "change-me"   # obrigatória: a sua própria, com 12 caracteres ou mais
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, depois abra <http://localhost:8080> e digite a senha. Todas as
variáveis, HTTPS atrás de um proxy reverso, login único e guias para NAS:
[Docker](../wiki/docker.md).

</details>

## Documentação

| | |
|---|---|
| **Primeiros passos** | [Instalação](../wiki/install.md) · [Adicionar uma conta](../wiki/add-an-account.md) · [Atualização](../wiki/update.md) |
| **Farmar** | [Drops & insígnias](../wiki/drops-and-badges.md) · [Pontos do canal](../wiki/channel-points.md) · [Diário & estatísticas](../wiki/journal-and-statistics.md) · [Notificações](../wiki/notifications.md) · [Conta do Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Rodar em um servidor** | [Docker](../wiki/docker.md) · [Proxy reverso & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Servidor Linux](../wiki/linux-server.md) |
| **Scripts** | [API local & acesso remoto](../wiki/local-api-and-remote-access.md) · [Compilar a partir do código-fonte](../wiki/build-from-source.md) |
| **Ajuda** | [Perguntas frequentes](../wiki/faq.md) · [Como funciona](../wiki/how-it-works.md) · [Segurança e privacidade](../wiki/security-and-privacy.md) · [Comparação](../wiki/comparison.md) |

> [!WARNING]
> Este projeto não tem vínculo com a Twitch. Automatizar uma conta pode violar os termos
> da Twitch ou as regras de uma campanha.

Pela equipe por trás do [**Twitch Alerts 🔔**](https://ttv-alerts.com) e do
[**Kick Alerts 🔔**](https://kick-alerts.com), os bots do Discord que anunciam lives e
campanhas de Drops. [MIT](../../LICENSE). Inspirado no [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
no [Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
e nos forks deles.
