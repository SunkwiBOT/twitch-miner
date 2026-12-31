<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logo aplikacji Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Wypróbuj demo</a></h3>

<p align="center">
  <strong>Farmi Drops z Twitcha, odznaki i punkty kanału na tylu kontach, ile chcesz, bez przeglądarki i bez otwartej karty Twitcha.</strong><br>
  Aplikacja desktopowa na Linuksa, Windows i macOS albo ten sam panel WWW w Dockerze, na NAS-ie, Raspberry Pi lub w Home Assistant, <strong>od około 50 MB RAM</strong> na serwerze.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Najnowsze wydanie"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Pobrania"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platformy: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Obraz Dockera dla amd64 i arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Aplikacja Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Licencja AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Wyświetlenia">
</p>

<p align="center">
  <a href="#download"><strong>Pobierz</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Wypróbuj demo</a> •
  <a href="../wiki/README.md">Dokumentacja</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Zgłoś błąd</a>
</p>

<p align="center"><sub>
  <a href="../../README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es-ES.md">Español&nbsp;(España)</a> ·
  <a href="README.es-419.md">Español&nbsp;(Latinoamérica)</a> ·
  <a href="README.pt-PT.md">Português&nbsp;(Portugal)</a> ·
  <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.nl.md">Nederlands</a> ·
  <strong>Polski</strong> ·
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Prezentacja wideo aplikacji Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Czego potrzebuję?**

| Aplikacja | Integracja |
|---|---|
| Uruchamia Twitch Miner na urządzeniu z Home Assistant. Wymaga Home Assistant OS. | Pokazuje Twitch Miner w Home Assistant i nim steruje, gdziekolwiek działa: w aplikacji, w Dockerze, na serwerze NAS lub na innym komputerze. |
| [![Aplikacja Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integracja Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Działają razem: aplikacja uruchamia Twitch Miner, a integracja dodaje jego konta do Twoich paneli i automatyzacji.

## Funkcje

<table>
<tr><th>Funkcja</th><th width="346">W działaniu</th></tr>
<tr>
<td><strong>Wiele kont, jedna aplikacja</strong><br>Każde konto farmi to, co zostawiają włączone jego przełączniki: Drops, odznaki, punkty kanału. Jego Przegląd pokazuje, co ogląda teraz, co będzie dalej i dlaczego. Strona Start pokazuje kampanię, którą farmi każde konto, jej daty i jej pasek postępu.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Trzy konta farmiące jednocześnie na stronie Start"></a></td>
</tr>
<tr>
<td><strong>Co farmić, w jakiej kolejności</strong><br>Lista farmienia dla każdego konta: kategorie priorytetowe, posiadane gry na Steamie, wymagana subskrypcja, odznaki i zadania, przedmioty w grze, emotki, połączone i niepołączone kategorie. Przeciągaj wiersze, wyłącz któryś, zostaw tylko przypięte kampanie. Niepołączone kategorie można ograniczyć do Twoich kategorii priorytetowych. Pasek kampanii ma odcinek na każdą nagrodę: wskaż go, aby zobaczyć jej minuty i stan.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Kolejność farmienia: przesunięta kampania, dodana kategoria, a potem kampania farmiona jako pierwsza"></a></td>
</tr>
<tr>
<td><strong>Najpierw Twoje gry ze Steama</strong><br>Połącz swoje konta Steam w serwisie ttv-alerts.com albo wpisz własny klucz Steam Web API: kampanie posiadanych gier dostają własny wiersz na liście farmienia, a Ty dowiadujesz się, gdy któraś nie zdąży się już ukończyć. Jedyne połączone konto Steam zostaje wybrane samo.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Konto Steam i jego posiadane gry, a potem wiersz „Posiadane gry na Steamie”"></a></td>
</tr>
<tr>
<td><strong>Każda kampania i odznaka</strong><br>Każda trwająca kampania Drops i każda globalna odznaka czatu, w widoku kalendarza albo kart, z wyszukiwarką, filtrami i szczegółami każdej kampanii. Każda kampania pokazuje datę rozpoczęcia i zakończenia oraz pozostały czas; nagroda, ilu subskrypcji wymaga.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Strona Dropy i odznaki w widoku kalendarza, karty, a potem szczegóły kampanii"></a></td>
</tr>
<tr>
<td><strong>Odznaki i zadania (beta)</strong><br>Odznaki z Drops, zadania Twitcha, ewolucje i odznaki Recap, farmione w Twojej kolejności; kolekcja odznak każdego konta.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Wszystkie odznaki, kolekcja odznak konta, a potem jego lista farmienia"></a></td>
</tr>
<tr>
<td><strong>Odznaki twórców (beta)</strong><br>Odznaki, które kanały dają za oglądanie podczas wydarzenia, farmione na kanałach z Twojej listy i tych, które obserwujesz, gdy tylko to włączysz. Każdą odznakę widać i można jej używać tylko na kanale jej twórcy, nie na całym Twitchu. Lista pokazuje też odznaki kanału za subskrypcję i Bity, wraz z Twoim postępem.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Odznaki twórców z kanałów konta, a potem inne odznaki kanału"></a></td>
</tr>
<tr>
<td><strong>Ekwipunek i odbieranie</strong><br>Nagrody do odebrania, oczekujące na połączenie konta wydawcy i odebrane: „Odbierz wszystkie” albo odbieranie automatyczne.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Ekwipunek na Twitchu i „Odbierz wszystkie”"></a></td>
</tr>
<tr>
<td><strong>Wykluczenia, obok siebie</strong><br>Ignoruj kampanię, drop albo odznakę, wykluczaj kategorię lub słowo, osobno dla Drops, odznak lub punktów kanału; pominięta kampania podaje powód. Kanał można pominąć wszędzie.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Wykluczona kategoria i słowo, a potem wyłączona strona"></a></td>
</tr>
<tr>
<td><strong>Twoje kanały</strong><br>Dodawaj je przez wyszukiwarkę Twitcha, edytuj kilka naraz, importuj listę, listę innego konta lub obserwowane kanały; kolejność oglądania i cel dla każdego kanału. „Zmień” opuszcza oglądany kanał, na chwilę lub na zawsze.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Kanał dodany przez wyszukiwarkę Twitcha"></a></td>
</tr>
<tr>
<td><strong>Punkty kanału</strong><br>Skrzynki bonusowe, najazdy, momenty, serie oglądania, obecność na czacie; 3 transmisje naraz, gdy farmiony jest drop. Seria oglądania jest ratowana po przegapionej transmisji.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Kanał z listy oglądany dla dropa i dla swoich punktów kanału"></a></td>
</tr>
<tr>
<td><strong>Prognozy</strong><br>Obstawiaj według strategii lub własnej tabeli stawek, o stałej porze albo gdy tylko spełnią się Twoje warunki, albo na wynik o wybranym przez Ciebie tytule. Wpływ Twojej stawki na kurs jest uwzględniany, a limit strat zatrzymuje obstawianie na kanale. Wirtualne strategie sprawdzają inne ustawienia bez wydawania Twoich punktów kanału, a szczegółowa historia zachowuje każdą prognozę. Domyślnie wyłączone.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Strategie obstawiania, nowa utworzona z tabeli stawek, a potem historia zakładów"></a></td>
</tr>
<tr>
<td><strong>Spam punktów kanału</strong><br>Wymień niestandardową nagrodę kanału do 25 razy z rzędu, każda seria w Dzienniku.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Nagroda wymieniona 10 razy, trafiająca na czat kanału"></a></td>
</tr>
<tr>
<td><strong>Zastosuj do innych kont</strong><br>Zmiana wprowadzona na jednym koncie, powtórzona na zaznaczonych kontach, bez naruszania niczego innego. Skopiuj za jednym razem ustawienia innego konta albo wyeksportuj do pliku wybrane konta i ustawienia.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Zmienione ustawienie, a potem zastosowane do dwóch innych kont"></a></td>
</tr>
<tr>
<td><strong>Dziennik</strong><br>Każde zdarzenie, każde żądanie i, jeśli chcesz, każda prognoza, filtrowane według konta, poziomu i typu, eksportowane jako CSV lub JSON. Komunikat o błędzie mówi, co się dzieje, i prowadzi do szczegółów.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Logi techniczne Dziennika, przefiltrowane, a potem skopiowane"></a></td>
</tr>
<tr>
<td><strong>Statystyki</strong><br>Punkty kanału, Drops, czas oglądania i prognozy w ciągu 7, 30 lub 90 dni oraz krzywa punktów każdego kanału.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Statystyki za 30 dni, a potem krzywa punktów kanału"></a></td>
</tr>
<tr>
<td><strong>Twoje statystyki na ttv-alerts.com</strong><br>Opcjonalnie: obejrzane minuty, zdobyte punkty i odebrane dropy godzina po godzinie, dostępne zdalnie, oraz bieżący stan Twitch Miner na telefonie, PC i w rozszerzeniu. Twitch Miner co 15 minut wysyła, co robi każde konto (jego stan, co ogląda, postęp jego kampanii i jego problemy), a wcześniej, gdy konto zostanie wstrzymane lub ma problem. Widnieje tam pod nazwą z „Nazwa wyświetlana w Twitch Alerts”, nigdy pod nazwą komputera.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="Konto ttv-alerts.com w ustawieniach aplikacji, a potem „Synchronizuj z Twitch Alerts” konta"></a></td>
</tr>
<tr>
<td><strong>Powiadomienia</strong><br>Discord, Telegram, ntfy i webhooki: pełne, zwięzłe lub własne wiadomości z podglądem na żywo i wzmianką o roli lub członku na Discordzie, dla każdego konta i we własnym języku. Podsumowanie dnia przychodzi jako obraz lub tekst.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Formaty wiadomości: zwykły, kompaktowy lub niestandardowy"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Aplikacja z panelem na pasku bocznym Home Assistant oraz integracja z czujnikami, zdarzeniami i akcjami każdego konta. Z integracją pasek boczny pokazuje własną ikonę Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner na pasku bocznym Home Assistant"></a></td>
</tr>
<tr>
<td><strong>Lokalne API i zdalny dostęp</strong><br>Tokeny z własnymi uprawnieniami, podpisane webhooki i strumień zdarzeń na żywo; panel na telefonie przez Cloudflare Quick Tunnel lub Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Zdalny dostęp otwarty przez Cloudflare Quick Tunnel, z adresem i kodem QR"></a></td>
</tr>
<tr>
<td><strong>Komputer lub serwer</strong><br>Linux, Windows i macOS albo Docker, NAS, Raspberry Pi lub systemd: ten sam panel, około 80 MB pamięci przy 5 kontach. Komputer nie zasypia, gdy konto farmi; na serwerze hasło wybierasz w przeglądarce.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Aplikacja desktopowa i panel Dockera, każde proponujące swoją aktualizację"></a></td>
</tr>
<tr>
<td><strong>Bezpieczny domyślnie</strong><br>Bez hasła do Twitcha, sesje zaszyfrowane na dysku, opcjonalne hasło aplikacji, podpisane aktualizacje instalowane, gdy tego zechcesz.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Ustawione hasło aplikacji, aplikacja zablokowana, a potem odblokowana"></a></td>
</tr>
<tr>
<td><strong>29 języków</strong><br>Jasny i ciemny motyw, ikona w zasobniku, powiadomienia systemowe; każda strona pamięta, jak ją zostawiłeś. Rozmiar interfejsu od 80 do 150 % w aplikacji na komputer.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Języki, jasny i ciemny motyw, powiadomienie systemowe i uruchamianie razem z systemem"></a></td>
</tr>
</table>

> [!NOTE]
> Logowanie do konta [ttv-alerts.com](https://ttv-alerts.com), w sekcji **Ustawienia aplikacji › Twitch Alerts › Konto Twitch Alerts**,
> jest opcjonalne: daje katalog Drops co 2 minuty i Twoje statystyki w serwisie ttv-alerts.com.
> Co aplikacja wysyła i kiedy: [Bezpieczeństwo i prywatność](../wiki/security-and-privacy.md).

## <a name="download"></a>Pobieranie

| Windows | macOS | Linux | Serwer |
|---|---|---|---|
| [Instalator](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [wersja przenośna](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [instalator](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [wersja przenośna](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Obraz dysku](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 lub nowszy, Intel i Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Serwer Linux](../wiki/linux-server.md)<br><sub>amd64 i arm64</sub> |

<details>
<summary><strong>macOS</strong>: pierwsze uruchomienie</summary>

Wersja na macOS nie jest notaryzowana: za pierwszym razem otwórz aplikację, a potem przejdź do
**Ustawienia systemowe › Prywatność i ochrona** i kliknij **Otwórz mimo to**. Polecenia terminala,
foldery danych i odinstalowanie: [Instalacja](../wiki/install.md).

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

`docker compose up -d`, potem od razu otwórz <http://localhost:8080>: hasło wybiera pierwsza osoba, która to zrobi.
Wszystkie zmienne, HTTPS za reverse proxy, logowanie jednokrotne i poradniki dla NAS-ów:
[Docker](../wiki/docker.md).

</details>

## Dokumentacja

| | |
|---|---|
| **Pierwsze kroki** | [Instalacja](../wiki/install.md) · [Dodawanie konta](../wiki/add-an-account.md) · [Na telefonie](../wiki/phone.md) · [Aktualizacja](../wiki/update.md) |
| **Farmienie** | [Dropy & odznaki](../wiki/drops-and-badges.md) · [Punkty kanału](../wiki/channel-points.md) · [Dziennik i statystyki](../wiki/journal-and-statistics.md) · [Powiadomienia](../wiki/notifications.md) · [Konto Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Uruchamianie na serwerze** | [Docker](../wiki/docker.md) · [Reverse proxy i SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Serwer Linux](../wiki/linux-server.md) |
| **Skrypty** | [Lokalne API i zdalny dostęp](../wiki/local-api-and-remote-access.md) · [Kompilacja ze źródeł](../wiki/build-from-source.md) |
| **Pomoc** | [Najczęstsze pytania](../wiki/faq.md) · [Jak to działa](../wiki/how-it-works.md) · [Bezpieczeństwo i prywatność](../wiki/security-and-privacy.md) · [Porównanie](../wiki/comparison.md) |

> [!WARNING]
> Ten projekt nie jest powiązany z Twitchem. Automatyzacja konta może naruszać regulamin
> Twitcha lub zasady kampanii.

Od zespołu stojącego za [**Twitch Alerts 🔔**](https://ttv-alerts.com) i
[**Kick Alerts 🔔**](https://kick-alerts.com), botami Discord, które ogłaszają transmisje na żywo i
kampanie Drops. [AGPL-3.0](../../LICENSE). Inspirowany przez [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
i ich forki.
