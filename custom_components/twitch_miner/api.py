"""Client for Twitch Miner's local API."""

from __future__ import annotations

from collections.abc import AsyncIterator
from dataclasses import dataclass
from http import HTTPStatus
import json
import logging
from typing import Any, Protocol

import aiohttp

from .const import STREAM_READ_TIMEOUT

_LOGGER = logging.getLogger(__name__)
REQUEST_TIMEOUT = aiohttp.ClientTimeout(total=30)
STREAM_TIMEOUT = aiohttp.ClientTimeout(total=None, sock_connect=30, sock_read=STREAM_READ_TIMEOUT)
STREAM_LINE_MAX_BYTES = 16 * 1024 * 1024


# ! The permissions that let a token send commands (`/api/command`).
WRITE_PERMISSIONS = frozenset({"ACCOUNTS_WRITE", "ADMIN"})

# ! The code of a command refused while the app password locks the miner.
VAULT_LOCKED = "VAULT_LOCKED"


class _ChunkedBody(Protocol):
    """What the stream parser reads from: the part of `StreamReader` it uses."""

    def iter_any(self) -> AsyncIterator[bytes]: ...


SNAPSHOT_EVENT = "snapshot"


class TwitchMinerError(Exception):
    """Base error of the local API."""


class TwitchMinerConnectionError(TwitchMinerError):
    """The miner could not be reached."""


class TwitchMinerAuthError(TwitchMinerError):
    """The token is unknown, revoked, expired, or refused from this address."""


class TwitchMinerInvalidResponseError(TwitchMinerError):
    """The address answered, but not as Twitch Miner's local API does."""


class TwitchMinerApiError(TwitchMinerError):
    """The miner answered with one of its error codes."""

    def __init__(self, status: int, code: str) -> None:
        super().__init__(f"{status} {code}")
        self.status = status
        self.code = code


class TwitchMinerPermissionError(TwitchMinerApiError):
    """The token lacks the permission a route or command needs."""


class TwitchMinerHostNotAllowedError(TwitchMinerApiError):
    """The miner refused the Host name Home Assistant reaches it at."""


class TwitchMinerApiDisabledError(TwitchMinerApiError):
    """The miner's local API is turned off: no route answers a token."""


@dataclass(frozen=True, slots=True)
class StreamMessage:
    """One message of the live event stream."""

    event: str
    data: Any


class TwitchMinerClient:
    """Talks to one Twitch Miner over its local API."""

    def __init__(self, session: aiohttp.ClientSession, url: str, token: str) -> None:
        self._session = session
        self._url = url.rstrip("/")
        self._headers = {"Authorization": f"Bearer {token}"}

    @property
    def url(self) -> str:
        return self._url

    async def _request(self, method: str, path: str, body: Any = None) -> Any:
        try:
            async with self._session.request(
                method,
                f"{self._url}{path}",
                headers=self._headers,
                json=body,
                timeout=REQUEST_TIMEOUT,
            ) as response:
                await _raise_for_status(response)

                if response.status == HTTPStatus.NO_CONTENT:
                    return None

                return await response.json()
        except (aiohttp.ClientError, TimeoutError) as err:
            raise TwitchMinerConnectionError(str(err)) from err
        except ValueError as err:
            raise TwitchMinerInvalidResponseError("not a JSON answer") from err

    async def snapshot(self) -> dict[str, Any]:
        """The whole app state."""
        return _field(await self._request("GET", "/api/snapshot"), "snapshot")

    async def catalog(self) -> list[dict[str, Any]]:
        """The Drops catalogue (`drops:read`)."""
        return _field(await self._request("GET", "/api/catalog"), "campaigns")

    async def command(self, command: dict[str, Any]) -> None:
        """Send one of the dashboard's commands."""
        await self._request("POST", "/api/command", command)

    async def can_write(self) -> bool:
        """Whether the token may send commands (`accounts:write`, or `admin`)."""
        auth = _field(await self._request("GET", "/api/auth"), "auth")

        return bool(WRITE_PERMISSIONS & set(auth.get("permissions", [])))

    async def events(self) -> AsyncIterator[StreamMessage]:
        """The live event stream: a snapshot first, then every change and journal entry."""
        try:
            async with self._session.get(
                f"{self._url}/api/local-api/events",
                headers={**self._headers, "Accept": "text/event-stream"},
                timeout=STREAM_TIMEOUT,
            ) as response:
                await _raise_for_status(response)

                async for message in _parse_stream(response.content):
                    yield message
        except (aiohttp.ClientError, TimeoutError) as err:
            raise TwitchMinerConnectionError(str(err)) from err


def _field(answer: Any, name: str) -> Any:
    if not isinstance(answer, dict) or name not in answer:
        raise TwitchMinerInvalidResponseError(f"no {name} in the answer")

    return answer[name]


async def _raise_for_status(response: aiohttp.ClientResponse) -> None:
    if response.status < HTTPStatus.BAD_REQUEST:
        return

    if response.status == HTTPStatus.UNAUTHORIZED:
        raise TwitchMinerAuthError

    try:
        code = str((await response.json(content_type=None))["code"])
    except ValueError, KeyError, TypeError, aiohttp.ClientError:
        code = "UNKNOWN_ERROR"

    if code == "MISSING_PERMISSION":
        raise TwitchMinerPermissionError(response.status, code)

    if code == "HOST_NOT_ALLOWED":
        raise TwitchMinerHostNotAllowedError(response.status, code)

    # ! Every route the integration calls exists: not found means the local API is off.
    if response.status == HTTPStatus.NOT_FOUND and code == "NOT_FOUND":
        raise TwitchMinerApiDisabledError(response.status, code)

    raise TwitchMinerApiError(response.status, code)


# ! A snapshot is one `data:` line, often past aiohttp's line limit: lines are split here.
async def _lines(content: _ChunkedBody) -> AsyncIterator[str]:
    partial: list[bytes] = []
    size = 0

    async for chunk in content.iter_any():
        *complete, rest = chunk.split(b"\n")

        if complete:
            complete[0] = b"".join([*partial, complete[0]])
            partial = []
            size = 0

            for line in complete:
                yield line.decode("utf-8").removesuffix("\r")

        if rest:
            partial.append(rest)
            size += len(rest)

            if size > STREAM_LINE_MAX_BYTES:
                raise TwitchMinerConnectionError("stream line too long")


async def _parse_stream(content: _ChunkedBody) -> AsyncIterator[StreamMessage]:
    event = "message"
    data: list[str] = []

    async for line in _lines(content):
        if not line:
            if data:
                try:
                    payload = json.loads("\n".join(data))
                except ValueError:
                    _LOGGER.debug("Skipped a %s stream message that is not JSON", event)
                else:
                    yield StreamMessage(event, payload)

            event = "message"
            data = []
            continue

        if line.startswith(":"):
            continue

        field, _, value = line.partition(":")
        value = value.removeprefix(" ")

        if field == "event":
            event = value
        elif field == "data":
            data.append(value)
