<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Logotipo de Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Farmea Drops, insignias y puntos de canal de Twitch en tantas cuentas como quieras, sin navegador y sin ninguna pestaña de Twitch abierta.</strong><br>
  Una app de escritorio para Linux, Windows y macOS, o el mismo panel web en Docker, un NAS, una Raspberry Pi o Home Assistant.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Última versión"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Descargas"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plataformas: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Imagen de Docker para amd64 y arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="App de Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="Licencia MIT"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visitas">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Añadir el repositorio a tu instancia de Home Assistant"></a>
</p>

<p align="center">
  <a href="#download"><strong>Descargar</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Prueba la demo</a> •
  <a href="../wiki/README.md">Documentación</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Informar de un error</a>
</p>

<p align="center"><sub>
  <a href="../../README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <strong>Español&nbsp;(España)</strong> ·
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
  <img src="../media/en/presentation.avif" alt="Presentación en vídeo de Twitch Miner">
</p>

## Funciones

| Función | En acción |
|---|---|
| **Muchas cuentas, una sola app**<br>Cada cuenta farmea lo que sus interruptores dejan activado: Drops, insignias, puntos de canal. Su Resumen muestra lo que ve ahora, lo que viene después y por qué. La página de Inicio muestra la campaña que farmea cada cuenta, sus fechas y su barra de progreso. | <img src="../media/en/accounts-mining.avif" width="320" alt="Tres cuentas farmeando a la vez, en la página Inicio"> |
| **Qué farmear, en orden**<br>Una lista de farmeo por cuenta: categorías prioritarias, juegos de Steam que tienes, requiere suscripción, insignias y misiones, objetos del juego, emotes, categorías vinculadas y no vinculadas. Arrastra las filas, desactiva alguna, deja solo tus campañas fijadas. La barra de una campaña tiene un tramo por recompensa: señala uno para ver sus minutos y su estado. | <img src="../media/en/drops-order.avif" width="320" alt="El orden de farmeo: una campaña movida, una categoría añadida y, después, una campaña farmeada primero"> |
| **Tus juegos de Steam primero**<br>Vincula tus cuentas de Steam en ttv-alerts.com, o introduce tu propia clave de Steam Web API: las campañas de los juegos que tienes tienen su propia fila en la lista de farmeo, y te avisa cuando una ya no puede completarse a tiempo. La única cuenta de Steam vinculada se elige sola. | <img src="../media/en/steam-games.avif" width="320" alt="Una cuenta de Steam y sus juegos y, después, la fila «Juegos de Steam que tienes»"> |
| **Todas las campañas e insignias**<br>Todas las campañas de Drops en curso y todas las insignias globales del chat, en forma de calendario o de tarjetas, con búsqueda, filtros y la ficha de cada campaña. Cada campaña muestra sus fechas de inicio y fin y el tiempo que le queda; una recompensa, cuántas suscripciones pide. | <img src="../media/en/drops-catalogue.avif" width="320" alt="La página Drops & insignias en forma de calendario, las tarjetas y, después, la ficha de una campaña"> |
| **Insignias y misiones (beta)**<br>Drops de insignias, misiones de Twitch, evoluciones e insignias del Recap, farmeados en tu orden; la colección de insignias de cada cuenta. | <img src="../media/en/badges.avif" width="320" alt="Todas las insignias, la colección de insignias de una cuenta y luego su lista de farmeo"> |
| **Inventario y reclamaciones**<br>Recompensas por reclamar, en espera de la vinculación de la cuenta del editor y reclamadas: «Reclamar todo», o reclamadas automáticamente. | <img src="../media/en/drops-inventory.avif" width="320" alt="El inventario de Twitch y «Reclamar todo»"> |
| **Exclusiones, por lado**<br>Ignora una campaña, un Drop o una insignia, excluye una categoría o una palabra, para Drops, insignias o puntos de canal por separado; una campaña descartada indica por qué. | <img src="../media/en/exclusions.avif" width="320" alt="Una categoría y una palabra excluidas y, después, un lado desactivado"> |
| **Tus canales**<br>Añádelos mediante la búsqueda de Twitch, edita varios a la vez, importa una lista, la de otra cuenta o los canales seguidos; un orden de visualización y un objetivo por canal. | <img src="../media/en/streamer-add.avif" width="320" alt="Un canal añadido mediante la búsqueda de Twitch"> |
| **Puntos de canal**<br>Cofres de bonificación, raids, momentos, rachas de visualización, predicciones, presencia en el chat; 3 directos a la vez mientras se farmea un Drop. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="Un canal de la lista, visto para un Drop y por sus puntos de canal"> |
| **Spam de puntos de canal**<br>Canjea una recompensa personalizada de un canal hasta 25 veces seguidas, cada ráfaga en el Diario. | <img src="../media/en/spam-points.avif" width="320" alt="Una recompensa canjeada 10 veces, que llega al chat del canal"> |
| **Aplicar a otras cuentas**<br>Un cambio hecho en una cuenta, repetido en las cuentas que marques, sin tocar nada más. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="Un ajuste cambiado y, después, aplicado a otras dos cuentas"> |
| **Diario**<br>Cada evento y cada solicitud, filtrados por cuenta, nivel y tipo, exportados en CSV o JSON. | <img src="../media/en/journal-requests.avif" width="320" alt="Los registros técnicos del Diario, filtrados y, después, copiados"> |
| **Estadísticas**<br>Puntos de canal, Drops, tiempo de visualización y predicciones en 7, 30 o 90 días, y la curva de puntos de cada canal. | <img src="../media/en/stats.avif" width="320" alt="Las Estadísticas en 30 días y, después, la curva de puntos de un canal"> |
| **Tus estadísticas en ttv-alerts.com**<br>Opcional: minutos vistos, puntos ganados y Drops reclamados hora a hora, consultables a distancia, y el estado en directo de Twitch Miner en tu móvil, tu PC y la extensión. Twitch Miner envía lo que hace cada cuenta (su estado, lo que ve, el progreso de sus campañas y sus problemas) cada 15 minutos, y antes cuando una cuenta se pausa o tiene un problema. Allí aparece con el nombre de «Nombre que se muestra en Twitch Alerts», nunca con el nombre del ordenador. | <img src="../media/en/site-stats.avif" width="320" alt="La cuenta de ttv-alerts.com en los ajustes de la app y, después, «Sincronizar con Twitch Alerts» de una cuenta"> |
| **Notificaciones**<br>Discord, Telegram y webhooks: mensajes normales, compactos o tuyos con vista previa en directo, por cuenta y en su propio idioma. | <img src="../media/en/notifications.avif" width="320" alt="Los formatos de mensaje: normal, compacto o personalizado"> |
| **Home Assistant**<br>Una app con el panel en la barra lateral de Home Assistant, y una integración con los sensores, eventos y acciones de cada cuenta. Con la integración, la barra lateral muestra el icono propio de Twitch Miner. | <img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner en la barra lateral de Home Assistant"> |
| **API local y acceso remoto**<br>Tokens con sus propios permisos, webhooks firmados y un flujo de eventos en directo; el panel en tu móvil a través de Cloudflare Quick Tunnel o Tailscale. | <img src="../media/en/remote-access.avif" width="320" alt="Acceso remoto abierto a través de un Cloudflare Quick Tunnel, con su dirección y su código QR"> |
| **Escritorio o servidor**<br>Linux, Windows y macOS, o Docker, un NAS, una Raspberry Pi o systemd: el mismo panel, unos 3 MB de memoria por cuenta. | <img src="../media/en/updates.avif" width="320" alt="La app de escritorio y el panel de Docker, cada uno ofreciendo su actualización"> |
| **Seguro por defecto**<br>Sin contraseña de Twitch, sesiones cifradas en el disco, una contraseña de la app opcional, actualizaciones firmadas instaladas cuando tú lo decides. | <img src="../media/en/security-lock.avif" width="320" alt="Una contraseña de la app definida, la app bloqueada y, después, desbloqueada"> |
| **29 idiomas**<br>Temas claro y oscuro, icono en la bandeja, notificaciones de escritorio; cada página recuerda cómo la dejaste. Un tamaño de la interfaz de 80 a 150 % en la aplicación de escritorio. | <img src="../media/en/basics.avif" width="320" alt="Idiomas, temas claro y oscuro, una notificación de escritorio e inicio con el sistema"> |

> [!NOTE]
> Iniciar sesión en una cuenta de [ttv-alerts.com](https://ttv-alerts.com), en
> **Ajustes de la app › Twitch Alerts › Cuenta de Twitch Alerts**, es opcional: aporta el catálogo
> de Drops cada 2 minutos y tus estadísticas en ttv-alerts.com. Qué envía la app, y cuándo:
> [Seguridad y privacidad](../wiki/security-and-privacy.md).

## <a name="download"></a>Descarga

| Windows | macOS | Linux | Servidor |
|---|---|---|---|
| [Instalador](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portátil](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [instalador](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portátil](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Imagen de disco](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 o posterior, Intel y Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Servidor Linux](../wiki/linux-server.md)<br><sub>amd64 y arm64</sub> |

<details>
<summary><strong>macOS</strong>: el primer arranque</summary>

La versión para macOS no está notarizada: la primera vez, abre la app y luego permítela en
**Ajustes del Sistema › Privacidad y seguridad** con **Abrir igualmente**. Comandos de terminal,
carpetas de datos y desinstalación: [Instalación](../wiki/install.md).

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
      MINER_PASSWORD: "change-me"   # obligatoria: la tuya, de 12 caracteres o más
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, luego abre <http://localhost:8080> e introduce la contraseña. Todas las
variables, HTTPS detrás de un proxy inverso, inicio de sesión único y guías para NAS:
[Docker](../wiki/docker.md).

</details>

## Documentación

| | |
|---|---|
| **Primeros pasos** | [Instalación](../wiki/install.md) · [Añadir una cuenta](../wiki/add-an-account.md) · [Actualizar](../wiki/update.md) |
| **Farmear** | [Drops & insignias](../wiki/drops-and-badges.md) · [Puntos de canal](../wiki/channel-points.md) · [Diario y estadísticas](../wiki/journal-and-statistics.md) · [Notificaciones](../wiki/notifications.md) · [Cuenta de Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Ejecutar en un servidor** | [Docker](../wiki/docker.md) · [Proxy inverso y SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Servidor Linux](../wiki/linux-server.md) |
| **Scripts** | [API local y acceso remoto](../wiki/local-api-and-remote-access.md) · [Compilar desde el código fuente](../wiki/build-from-source.md) |
| **Ayuda** | [Preguntas frecuentes](../wiki/faq.md) · [Cómo funciona](../wiki/how-it-works.md) · [Seguridad y privacidad](../wiki/security-and-privacy.md) · [Comparación](../wiki/comparison.md) |

> [!WARNING]
> Este proyecto no está afiliado a Twitch. Automatizar una cuenta puede incumplir las
> condiciones de Twitch o las reglas de una campaña.

Del equipo de [**Twitch Alerts 🔔**](https://ttv-alerts.com) y
[**Kick Alerts 🔔**](https://kick-alerts.com), los bots de Discord que anuncian directos y
campañas de Drops. [MIT](../../LICENSE). Inspirado en [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
y sus forks.
