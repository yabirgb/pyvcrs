from __future__ import annotations

from typing import Callable


class Request:
    method: str
    url: str
    body: str
    headers: dict[str, str]

    def __init__(
        self,
        method: str,
        url: str,
        body: str | None = ...,
        headers: dict[str, str] | None = ...,
    ) -> None: ...

    def host(self) -> str | None: ...
    def scheme(self) -> str: ...
    def port(self) -> int | None: ...
    def path(self) -> str: ...
    def query(self) -> dict[str, list[str]] | None: ...


class Response:
    body: bytes
    headers: dict[str, list[str]]
    status: int

    def __init__(
        self,
        body: bytes | None = ...,
        headers: dict[str, list[str]] | None = ...,
        status: int = ...,
    ) -> None: ...


class RecordEntry:
    request: Request
    response: Response

    def __init__(self, request: Request, response: Response) -> None: ...


Matcher = Callable[[Request, Request], bool]


def load_cassette(path: str) -> list[RecordEntry]: ...

def request_matches(
    r1: Request,
    r2: Request,
    matchers: list[object],
    fast_fail: bool | None = ...,
) -> tuple[list[str], list[str]]: ...

def find_match(
    request: Request,
    entries: list[RecordEntry],
    matchers: list[object],
    fast_fail: bool | None = ...,
) -> RecordEntry | None: ...
