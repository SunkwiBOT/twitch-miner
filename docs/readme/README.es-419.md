<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logo de Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Prueba la demo</a></h3>

<p align="center">
  <strong>Farmea Drops, emblemas y puntos del canal de Twitch en tantas cuentas como quieras, sin navegador ni pestañas de Twitch abiertas.</strong><br>
  Una app de escritorio para Linux, Windows y macOS, o el mismo panel web en Docker, un NAS, una Raspberry Pi o Home Assistant, <strong>desde unos 50 MB de RAM</strong> en un servidor.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Versión más reciente"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Descargas"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plataformas: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Imagen de Docker para amd64 y arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="App de Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Licencia AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visitas">
</p>

<p align="center">
  <a href="#download"><strong>Descargar</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Prueba la demo</a> •
  <a href="../wiki/README.md">Documentación</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Reportar un error</a>
</p>

<p align="center"><sub>
  <a href="../../README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es-ES.md">Español&nbsp;(España)</a> ·
  <strong>Español&nbsp;(Latinoamérica)</strong> ·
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Presentación en video de Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**¿Cuál necesito?**

| App | Integración |
|---|---|
| Ejecuta Twitch Miner en la máquina de Home Assistant. Necesita Home Assistant OS. | Muestra y controla Twitch Miner en Home Assistant, se ejecute donde se ejecute: en la app, en Docker, en un NAS o en otra computadora. |
| [![App Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integración Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Funcionan juntas: la app ejecuta Twitch Miner y la integración lleva sus cuentas a tus paneles y automatizaciones.

## Funciones

<table>
<tr><th>Función</th><th width="346">En acción</th></tr>
<tr>
<td><strong>Muchas cuentas, una sola app</strong><br>Cada cuenta farmea lo que sus interruptores dejan activado: Drops, emblemas, puntos del canal. Su Resumen muestra lo que ve ahora, lo que viene después y por qué. La página de Inicio muestra la campaña que farmea cada cuenta, sus fechas y su barra de progreso.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Tres cuentas farmeando al mismo tiempo, en la página Inicio"></a></td>
</tr>
<tr>
<td><strong>Qué farmear, en orden</strong><br>Una lista de farmeo por cuenta: categorías prioritarias, juegos de Steam que tienes, requiere suscripción, emblemas y misiones, objetos del juego, emotes, categorías vinculadas y no vinculadas. Arrastra las filas, desactiva alguna, deja solo tus campañas fijadas. Las categorías no vinculadas pueden limitarse a tus categorías prioritarias. La barra de una campaña tiene un tramo por recompensa: apunta a uno para ver sus minutos y su estado.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="El orden de farmeo: una campaña movida, una categoría agregada y, después, una campaña farmeada primero"></a></td>
</tr>
<tr>
<td><strong>Tus juegos de Steam primero</strong><br>Vincula tus cuentas de Steam en ttv-alerts.com, o ingresa tu propia clave de Steam Web API: las campañas de los juegos que tienes tienen su propia fila en la lista de farmeo, y te avisan cuando una ya no puede terminar a tiempo. La única cuenta de Steam vinculada se elige sola.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Una cuenta de Steam y sus juegos y, después, la fila “Juegos de Steam que tienes”"></a></td>
</tr>
<tr>
<td><strong>Todas las campañas y emblemas</strong><br>Todas las campañas de Drops activas y todos los emblemas globales del chat, en calendario o en tarjetas, con búsqueda, filtros y la ficha de cada campaña. Cada campaña muestra sus fechas de inicio y fin y el tiempo que le queda; una recompensa, cuántas suscripciones pide.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="La página Drops & emblemas en vista de calendario, las tarjetas y, después, la ficha de una campaña"></a></td>
</tr>
<tr>
<td><strong>Emblemas y misiones (beta)</strong><br>Emblemas de Drops, misiones de Twitch, evoluciones y emblemas de Recap, farmeados en tu orden; la colección de emblemas de cada cuenta.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Todos los emblemas, la colección de emblemas de una cuenta y, después, su lista de farmeo"></a></td>
</tr>
<tr>
<td><strong>Emblemas de creador (beta)</strong><br>Los emblemas que los canales dan por verlos durante un evento, farmeados en los canales de tu lista y en los que sigues en cuanto lo activas. Cada emblema solo se puede ver y usar en el canal de su creador, no en todo Twitch. También se muestran los emblemas de suscriptor y de Bits de un canal, con tu progreso.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Los emblemas de creador de los canales de una cuenta y, después, los otros emblemas de un canal"></a></td>
</tr>
<tr>
<td><strong>Inventario y reclamos</strong><br>Recompensas por reclamar, esperando la vinculación de la cuenta del editor y reclamadas: “Reclamar todo”, o reclamadas automáticamente.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="El inventario de Twitch y “Reclamar todo”"></a></td>
</tr>
<tr>
<td><strong>Exclusiones, lado por lado</strong><br>Ignora una campaña, un Drop o un emblema, excluye una categoría o una palabra, por separado para Drops, emblemas o puntos del canal; una campaña que queda fuera indica por qué. Un canal se puede dejar fuera de todo.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Una categoría y una palabra excluidas y, después, un lado desactivado"></a></td>
</tr>
<tr>
<td><strong>Tus canales</strong><br>Agrégalos con la búsqueda de Twitch, edita varios a la vez, importa una lista, la de otra cuenta o los canales seguidos; un orden de visualización y un objetivo por canal. "Cambiar" deja el canal que se está viendo, por un rato o para siempre.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Un canal agregado con la búsqueda de Twitch"></a></td>
</tr>
<tr>
<td><strong>Puntos del canal</strong><br>Cofres de bonificación, raids, momentos, rachas de visualización, presencia en el chat; 3 transmisiones a la vez mientras se farmea un Drop. Una racha de visualización se salva después de un stream perdido.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Un canal de la lista, mirado para un Drop y por sus puntos del canal"></a></td>
</tr>
<tr>
<td><strong>Predicciones</strong><br>Apuesta con una estrategia o con tu propia tabla de apuestas, a una hora fija o en cuanto se cumplan tus condiciones, o por el resultado cuyo título elijas. Se toma en cuenta el efecto de tu propia apuesta en la cuota, y un límite de pérdidas detiene las apuestas en un canal. Las estrategias virtuales prueban otros ajustes sin gastar tus puntos del canal, y un historial detallado guarda cada predicción. Desactivado de forma predeterminada.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Las estrategias de apuesta, una nueva creada con una tabla de apuestas y, después, el historial de las apuestas"></a></td>
</tr>
<tr>
<td><strong>Spam de puntos del canal</strong><br>Canjea la recompensa personalizada de un canal hasta 25 veces seguidas, cada ráfaga en la Bitácora.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Una recompensa canjeada 10 veces, que llega al chat del canal"></a></td>
</tr>
<tr>
<td><strong>Aplicar a otras cuentas</strong><br>Un cambio hecho en una cuenta, repetido en las cuentas que marques, sin tocar nada más. Copia de una vez la configuración de otra cuenta, o exporta a un archivo las cuentas y los ajustes que elijas.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Un ajuste cambiado y, después, aplicado a otras dos cuentas"></a></td>
</tr>
<tr>
<td><strong>Bitácora</strong><br>Cada evento, cada solicitud y, si quieres, cada predicción, filtrados por cuenta, nivel y tipo, exportados en CSV o JSON. Un mensaje de error dice qué ocurre y lleva a sus detalles.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Los registros técnicos de la Bitácora, filtrados y, después, copiados"></a></td>
</tr>
<tr>
<td><strong>Estadísticas</strong><br>Puntos del canal, Drops, tiempo de visualización y predicciones en 7, 30 o 90 días, y la curva de puntos de cada canal.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Las Estadísticas en 30 días y, después, la curva de puntos de un canal"></a></td>
</tr>
<tr>
<td><strong>Tus estadísticas en ttv-alerts.com</strong><br>Opcional: minutos vistos, puntos ganados y Drops reclamados hora por hora, consultables a distancia, y el estado en vivo de Twitch Miner en tu teléfono, PC y extensión. Twitch Miner envía lo que hace cada cuenta (su estado, lo que ve, el progreso de sus campañas y sus problemas) cada 15 minutos, y antes cuando una cuenta se pausa o tiene un problema. Allí aparece con el nombre de “Nombre que se muestra en Twitch Alerts”, nunca con el nombre de la computadora.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="La cuenta de ttv-alerts.com en la configuración de la app y, después, “Sincronizar con Twitch Alerts” de una cuenta"></a></td>
</tr>
<tr>
<td><strong>Notificaciones</strong><br>Discord, Telegram, ntfy y webhooks: mensajes normales, compactos o propios con vista previa en vivo y mención de un rol o un miembro de Discord, por cuenta y en su propio idioma. Un resumen del día llega como imagen o como texto.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Los formatos de mensaje: normal, compacto o personalizado"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Una app con el panel en la barra lateral de Home Assistant, y una integración con los sensores, eventos y acciones de cada cuenta. Con la integración, la barra lateral muestra el ícono propio de Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner en la barra lateral de Home Assistant"></a></td>
</tr>
<tr>
<td><strong>API local y acceso remoto</strong><br>Tokens con sus propios permisos, webhooks firmados y un flujo de eventos en vivo; el panel en tu celular a través de Cloudflare Quick Tunnel o Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Acceso remoto abierto a través de un Cloudflare Quick Tunnel, con su dirección y su código QR"></a></td>
</tr>
<tr>
<td><strong>Escritorio o servidor</strong><br>Linux, Windows y macOS, o Docker, un NAS, una Raspberry Pi o systemd: el mismo panel, unos 80 MB de memoria con 5 cuentas. La computadora sigue despierta mientras una cuenta farmea; en un servidor, eliges la contraseña en tu navegador.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="La app de escritorio y el panel de Docker, cada uno ofreciendo su actualización"></a></td>
</tr>
<tr>
<td><strong>Seguro de forma predeterminada</strong><br>Sin contraseña de Twitch, sesiones cifradas en el disco, una contraseña de la app opcional, actualizaciones firmadas que se instalan cuando tú lo decides.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Una contraseña de la app definida, la app bloqueada y, después, desbloqueada"></a></td>
</tr>
<tr>
<td><strong>29 idiomas</strong><br>Temas claro y oscuro, ícono en la bandeja, notificaciones de escritorio; cada página recuerda cómo la dejaste. Un tamaño de la interfaz de 80 a 150 % en la app de escritorio.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Idiomas, temas claro y oscuro, una notificación de escritorio e inicio con el sistema"></a></td>
</tr>
</table>

> [!NOTE]
> Iniciar sesión en una cuenta de [ttv-alerts.com](https://ttv-alerts.com), en
> **Configuración de la app › Twitch Alerts › Cuenta de Twitch Alerts**, es opcional: trae el
> catálogo de Drops cada 2 minutos y tus estadísticas en ttv-alerts.com. Qué envía la app,
> y cuándo: [Seguridad y privacidad](../wiki/security-and-privacy.md).

## <a name="download"></a>Descarga

| Windows | macOS | Linux | Servidor |
|---|---|---|---|
| [Instalador](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portátil](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [instalador](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portátil](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Imagen de disco](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 o posterior, Intel y Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Servidor Linux](../wiki/linux-server.md)<br><sub>amd64 y arm64</sub> |

<details>
<summary><strong>macOS</strong>: el primer inicio</summary>

La compilación para macOS no está notarizada: la primera vez, abre la app y luego permítela en
**Configuración del Sistema › Privacidad y seguridad** con **Abrir de todos modos**. Comandos de
terminal, carpetas de datos y desinstalación: [Instalación](../wiki/install.md).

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

`docker compose up -d`, luego abre <http://localhost:8080> de inmediato: la primera persona que lo abre elige la contraseña.
Todas las variables, HTTPS detrás de un proxy inverso, inicio de sesión único y guías para NAS:
[Docker](../wiki/docker.md).

</details>

## Documentación

| | |
|---|---|
| **Primeros pasos** | [Instalación](../wiki/install.md) · [Agregar una cuenta](../wiki/add-an-account.md) · [En el celular](../wiki/phone.md) · [Actualizar](../wiki/update.md) |
| **Farmear** | [Drops & emblemas](../wiki/drops-and-badges.md) · [Puntos del canal](../wiki/channel-points.md) · [Bitácora y estadísticas](../wiki/journal-and-statistics.md) · [Notificaciones](../wiki/notifications.md) · [Cuenta de Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Correr en un servidor** | [Docker](../wiki/docker.md) · [Proxy inverso y SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Servidor Linux](../wiki/linux-server.md) |
| **Scripts** | [API local y acceso remoto](../wiki/local-api-and-remote-access.md) · [Compilar desde el código fuente](../wiki/build-from-source.md) |
| **Ayuda** | [Preguntas frecuentes](../wiki/faq.md) · [Cómo funciona](../wiki/how-it-works.md) · [Seguridad y privacidad](../wiki/security-and-privacy.md) · [Comparación](../wiki/comparison.md) |

> [!WARNING]
> Este proyecto no está afiliado a Twitch. Automatizar una cuenta puede violar los
> términos de Twitch o las reglas de una campaña.

Del equipo detrás de [**Twitch Alerts 🔔**](https://ttv-alerts.com) y
[**Kick Alerts 🔔**](https://kick-alerts.com), los bots de Discord que anuncian transmisiones en vivo y
campañas de Drops. [AGPL-3.0](../../LICENSE). Inspirado en [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
y sus forks.
