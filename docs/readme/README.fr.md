<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logo de Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Essayer la démo</a></h3>

<p align="center">
  <strong>Farme les Drops, badges et points de chaîne Twitch sur autant de comptes que vous voulez, sans navigateur ni onglet Twitch ouvert.</strong><br>
  Une application de bureau pour Linux, Windows et macOS, ou le même tableau de bord web sur Docker, un NAS, un Raspberry Pi ou Home Assistant, <strong>à partir d’environ 50 Mo de RAM</strong> sur un serveur.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Dernière version"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Téléchargements"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plateformes : Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Image Docker pour amd64 et arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Application Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Licence AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Vues">
</p>

<p align="center">
  <a href="#download"><strong>Télécharger</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Essayer la démo</a> •
  <a href="../wiki/README.md">Documentation</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Signaler un bug</a>
</p>

<p align="center"><sub>
  <a href="../../README.md">English</a> ·
  <strong>Français</strong> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es-ES.md">Español&nbsp;(España)</a> ·
  <a href="README.es-419.md">Español&nbsp;(Latinoamérica)</a> ·
  <a href="README.pt-PT.md">Português&nbsp;(Portugal)</a> ·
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Présentation en vidéo de Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**De laquelle ai-je besoin ?**

| Application | Intégration |
|---|---|
| Fait tourner Twitch Miner sur la machine de Home Assistant. Nécessite Home Assistant OS. | Affiche et pilote Twitch Miner dans Home Assistant, où qu’il tourne : l’application, Docker, un NAS ou un autre ordinateur. |
| [![Application Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Intégration Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Elles fonctionnent ensemble : l’application fait tourner Twitch Miner, et l’intégration apporte ses comptes à vos tableaux de bord et automatisations.

## Fonctionnalités

<table>
<tr><th>Fonctionnalité</th><th width="346">En action</th></tr>
<tr>
<td><strong>Plusieurs comptes, une seule application</strong><br>Chaque compte farme ce que ses interrupteurs laissent actif : Drops, badges, points de chaîne. Sa Vue d’ensemble montre ce qu’il regarde maintenant, ce qui vient ensuite et pourquoi. L’Accueil montre la campagne que farme chaque compte, ses dates et sa barre de progression.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Trois comptes qui farment en même temps, sur l’accueil"></a></td>
</tr>
<tr>
<td><strong>Que farmer, dans quel ordre</strong><br>Une liste de farm par compte : catégories prioritaires, jeux Steam possédés, abonnement requis, badges et quêtes, objets en jeu, emotes, catégories associées et non associées. Glissez les lignes, désactivez-en une, ne gardez que vos campagnes épinglées. Les catégories non associées peuvent se limiter à vos catégories prioritaires. La barre d’une campagne a un segment par récompense : survolez-en un pour voir ses minutes et son état.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="L’ordre de farm : une campagne déplacée, une catégorie ajoutée, puis une campagne farmée en premier"></a></td>
</tr>
<tr>
<td><strong>Vos jeux Steam d’abord</strong><br>Associez vos comptes Steam sur ttv-alerts.com, ou saisissez votre propre clé Steam Web API : les campagnes des jeux que vous possédez ont leur propre ligne dans la liste de farm, et vous êtes prévenu lorsqu’une ne peut plus se terminer à temps. Le seul compte Steam associé est choisi tout seul.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Un compte Steam et ses jeux possédés, puis la ligne « Jeux Steam possédés »"></a></td>
</tr>
<tr>
<td><strong>Toutes les campagnes et tous les badges</strong><br>Chaque campagne Drops en cours et chaque badge de chat global, en calendrier ou en cartes, avec recherche, filtres et la fiche de chaque campagne. Chaque campagne affiche ses dates de début et de fin et son temps restant ; une récompense, combien d’abonnements elle demande.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="La page Drops & badges en calendrier, les cartes, puis la fiche d’une campagne"></a></td>
</tr>
<tr>
<td><strong>Badges et quêtes (bêta)</strong><br>Badges des Drops, quêtes Twitch, évolutions et badges Recap, farmés dans votre ordre ; la collection de badges de chaque compte.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Tous les badges, la collection de badges d’un compte, puis sa liste de farm"></a></td>
</tr>
<tr>
<td><strong>Badges de créateur (bêta)</strong><br>Les badges que des chaînes donnent à qui les regarde pendant un événement, farmés sur les chaînes de votre liste et celles que vous suivez, dès que vous les activez. Chaque badge est visible et utilisable uniquement sur la chaîne du créateur, pas sur tout Twitch. Les badges d’abonné et de Bits d’une chaîne sont listés aussi, avec votre progression.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Les badges de créateur des chaînes d’un compte, puis les autres badges d’une chaîne"></a></td>
</tr>
<tr>
<td><strong>Inventaire et récupération</strong><br>Récompenses à récupérer, en attente d’association du compte de l’éditeur, et récupérées : « Tout récupérer », ou récupérées automatiquement.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="L’inventaire Twitch et « Tout récupérer »"></a></td>
</tr>
<tr>
<td><strong>Exclusions par côté</strong><br>Ignorez une campagne, un Drop ou un badge, excluez une catégorie ou un mot, pour les Drops, les badges ou les points de chaîne séparément ; une campagne écartée indique pourquoi. Une chaîne peut être écartée de tout.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Une catégorie et un mot exclus, puis un côté désactivé"></a></td>
</tr>
<tr>
<td><strong>Vos chaînes</strong><br>Ajoutez-les par la recherche Twitch, modifiez-en plusieurs d’un coup, importez une liste, celle d’un autre compte ou les chaînes suivies ; un ordre de visionnage et un objectif par chaîne. « Changer » quitte la chaîne regardée, pour un moment ou pour toujours.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Une chaîne ajoutée par la recherche Twitch"></a></td>
</tr>
<tr>
<td><strong>Points de chaîne</strong><br>Coffres bonus, raids, moments, séries de visionnage, présence dans le chat ; 3 streams en même temps pendant qu’un Drop est farmé. Une série de visionnage est sauvée après un live manqué.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Une chaîne de la liste regardée pour un Drop et pour ses points de chaîne"></a></td>
</tr>
<tr>
<td><strong>Prédictions</strong><br>Pariez avec une stratégie ou votre propre tableau de mises, à un moment fixe ou dès que vos conditions sont remplies, ou sur l’issue dont vous choisissez le titre. L’effet de votre pari sur la cote est compté, et une limite de pertes arrête les paris sur une chaîne. Les stratégies virtuelles essaient d’autres réglages sans dépenser vos points de chaîne, et un historique détaillé garde chaque prédiction. Désactivé par défaut.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Les stratégies de pari, une nouvelle créée depuis un tableau de mises, puis l’historique des paris"></a></td>
</tr>
<tr>
<td><strong>Spam de points de chaîne</strong><br>Échangez une récompense personnalisée d’une chaîne jusqu’à 25 fois d’affilée, chaque rafale dans le Journal.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Une récompense échangée 10 fois, qui arrive dans le chat de la chaîne"></a></td>
</tr>
<tr>
<td><strong>Appliquer à d’autres comptes</strong><br>Un changement fait sur un compte, refait sur les comptes que vous cochez, sans toucher au reste. Copiez d’un coup les paramètres d’un autre compte, ou exportez dans un fichier les comptes et les paramètres que vous choisissez.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Un paramètre modifié, puis appliqué à deux autres comptes"></a></td>
</tr>
<tr>
<td><strong>Journal</strong><br>Chaque événement, chaque requête et, si vous le voulez, chaque prédiction, filtrés par compte, niveau et type, exportés en CSV ou JSON. Un message d’erreur dit ce qui se passe et mène à ses détails.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Les journaux techniques du Journal, filtrés, puis copiés"></a></td>
</tr>
<tr>
<td><strong>Statistiques</strong><br>Points de chaîne, Drops, temps de visionnage et prédictions sur 7, 30 ou 90 jours, et la courbe de points de chaque chaîne.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Les Statistiques sur 30 jours, puis la courbe de points d’une chaîne"></a></td>
</tr>
<tr>
<td><strong>Vos statistiques sur ttv-alerts.com</strong><br>Facultatif : minutes regardées, points gagnés et Drops récupérés heure par heure, consultables à distance, et l’état en direct de Twitch Miner sur votre téléphone, votre PC et l’extension. Twitch Miner envoie ce que fait chaque compte (son état, ce qu’il regarde, la progression de ses campagnes et ses problèmes) toutes les 15 minutes, et plus tôt lorsqu’un compte est mis en pause ou a un problème. Il y apparaît sous le nom choisi dans « Nom affiché sur Twitch Alerts », jamais sous le nom de l’ordinateur.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="Le compte ttv-alerts.com dans les paramètres de l’app, puis « Synchroniser avec Twitch Alerts » d’un compte"></a></td>
</tr>
<tr>
<td><strong>Notifications</strong><br>Discord, Telegram, ntfy et webhooks : messages normaux, compacts ou personnalisés avec un aperçu en direct et la mention d’un rôle ou d’un membre Discord, par compte et dans leur propre langue. Un résumé de la journée arrive en image ou en texte.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Les formats de message : normal, compact ou personnalisé"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Une application avec le tableau de bord dans la barre latérale de Home Assistant, et une intégration avec les capteurs, événements et actions de chaque compte. Avec l’intégration, la barre latérale affiche l’icône de Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner dans la barre latérale de Home Assistant"></a></td>
</tr>
<tr>
<td><strong>API locale et accès à distance</strong><br>Des tokens avec leurs propres permissions, des webhooks signés et un flux d’événements en direct ; le tableau de bord sur votre téléphone via Cloudflare Quick Tunnel ou Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="L’accès à distance ouvert via un Cloudflare Quick Tunnel, avec son adresse et son QR code"></a></td>
</tr>
<tr>
<td><strong>Bureau ou serveur</strong><br>Linux, Windows et macOS, ou Docker, un NAS, un Raspberry Pi ou systemd : le même tableau de bord, environ 80 Mo de mémoire avec 5 comptes. L’ordinateur reste éveillé tant qu’un compte farme ; sur un serveur, vous choisissez le mot de passe dans votre navigateur.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="L’application de bureau et le tableau de bord Docker, chacun proposant sa mise à jour"></a></td>
</tr>
<tr>
<td><strong>Sûr par défaut</strong><br>Pas de mot de passe Twitch, sessions chiffrées sur le disque, un mot de passe de l’application en option, des mises à jour signées installées lorsque vous le décidez.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Un mot de passe de l’application défini, l’application verrouillée, puis déverrouillée"></a></td>
</tr>
<tr>
<td><strong>29 langues</strong><br>Thèmes clair et sombre, icône dans la zone de notification, notifications de bureau ; chaque page se souvient de la façon dont vous l’avez laissée. Une taille de l’interface de 80 à 150 % dans l’application de bureau.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Langues, thèmes clair et sombre, une notification de bureau et le lancement au démarrage du système"></a></td>
</tr>
</table>

> [!NOTE]
> La connexion à un compte [ttv-alerts.com](https://ttv-alerts.com), dans
> **Paramètres de l’app › Twitch Alerts › Compte Twitch Alerts**, est facultative : elle apporte
> le catalogue des Drops toutes les 2 minutes et vos statistiques sur ttv-alerts.com. Ce que
> l’application envoie, et quand : [Sécurité et confidentialité](../wiki/security-and-privacy.md).

## <a name="download"></a>Télécharger

| Windows | macOS | Linux | Serveur |
|---|---|---|---|
| [Programme d’installation](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portable](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64 : [programme d’installation](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portable](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Image disque](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 ou version ultérieure, Intel et Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64 : [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Serveur Linux](../wiki/linux-server.md)<br><sub>amd64 et arm64</sub> |

<details>
<summary><strong>macOS</strong> : le premier lancement</summary>

La version macOS n’est pas notariée : la première fois, ouvrez l’application, puis allez dans
**Réglages Système › Confidentialité et sécurité** et cliquez sur **Ouvrir quand même**. Commandes
du terminal, dossiers de données et désinstallation : [Installation](../wiki/install.md).

</details>

<details>
<summary><a name="docker"></a><strong>Docker</strong> : <code>compose.yaml</code></summary>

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

`docker compose up -d`, puis ouvrez <http://localhost:8080> tout de suite : la première personne qui l’ouvre choisit le mot de passe.
Toutes les variables, le HTTPS derrière un reverse proxy, l’authentification unique et les guides NAS :
[Docker](../wiki/docker.md).

</details>

## Documentation

| | |
|---|---|
| **Premiers pas** | [Installation](../wiki/install.md) · [Ajouter un compte](../wiki/add-an-account.md) · [Sur votre téléphone](../wiki/phone.md) · [Mise à jour](../wiki/update.md) |
| **Farmer** | [Drops & badges](../wiki/drops-and-badges.md) · [Points de chaîne](../wiki/channel-points.md) · [Journal et statistiques](../wiki/journal-and-statistics.md) · [Notifications](../wiki/notifications.md) · [Compte Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Sur un serveur** | [Docker](../wiki/docker.md) · [Reverse proxy et SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Serveur Linux](../wiki/linux-server.md) |
| **Scripts** | [API locale et accès à distance](../wiki/local-api-and-remote-access.md) · [Compiler depuis les sources](../wiki/build-from-source.md) |
| **Aide** | [Questions fréquentes](../wiki/faq.md) · [Fonctionnement](../wiki/how-it-works.md) · [Sécurité et confidentialité](../wiki/security-and-privacy.md) · [Comparaison](../wiki/comparison.md) |

> [!WARNING]
> Ce projet n’est pas affilié à Twitch. Automatiser un compte peut enfreindre les
> conditions de Twitch ou les règles d’une campagne.

Par l’équipe de [**Twitch Alerts 🔔**](https://ttv-alerts.com) et
[**Kick Alerts 🔔**](https://kick-alerts.com), les bots Discord qui annoncent les lives et les
campagnes Drops. [AGPL-3.0](../../LICENSE). Inspiré de [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
de [Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
et de leurs forks.
