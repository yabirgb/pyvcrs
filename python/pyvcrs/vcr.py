from __future__ import annotations

import io
from dataclasses import dataclass, field
from types import TracebackType
from typing import Any, Callable, Iterable, Type
from urllib.parse import urlsplit

import pyvcrs_core as core
import urllib3

Matcher = Callable[[core.Request, core.Request], bool]


@dataclass(frozen=True)
class VCRConfig:
    record_mode: str = "none"
    decode_compressed_response: bool = True
    ignore_localhost: bool = True
    block_network: bool = False
    match_on: list[str] = field(default_factory=lambda: ["method", "uri"])


class VCR:
    def __init__(self, config: VCRConfig | None = None) -> None:
        self._config = config or VCRConfig()
        self._matchers: dict[str, Matcher] = {}
        self._original_urlopen = None

    @property
    def config(self) -> VCRConfig:
        return self._config

    def configure(self, **kwargs: Any) -> None:
        self._config = VCRConfig(**{**self._config.__dict__, **kwargs})

    def register_matcher(self, name: str, matcher: Matcher) -> None:
        self._matchers[name] = matcher

    def use_cassette(
        self, path: str, config: VCRConfig | None = None
    ) -> "_CassetteContext":
        cfg = config or self._config
        return _CassetteContext(self, path, cfg)


class _CassetteContext:
    def __init__(self, vcr: VCR, path: str, config: VCRConfig) -> None:
        self._vcr = vcr
        self._path = path
        self._config = config
        self._entries: list[core.RecordEntry] = []

    def __enter__(self) -> "_CassetteContext":
        self._entries = core.load_cassette(self._path)
        self._patch()
        return self

    def __exit__(
        self,
        exc_type: Type[BaseException] | None,
        exc: BaseException | None,
        tb: TracebackType | None,
    ) -> None:
        self._unpatch()

    def _patch(self) -> None:
        if self._vcr._original_urlopen is not None:
            return
        self._vcr._original_urlopen = urllib3.connectionpool.HTTPConnectionPool.urlopen

        def wrapped_urlopen(
            pool: urllib3.connectionpool.HTTPConnectionPool,
            method: str,
            url: str,
            body: Any = None,
            headers: dict[str, str] | None = None,
            *args: Any,
            **kwargs: Any,
        ) -> urllib3.response.HTTPResponse:
            if _should_ignore(url, pool, self._config.ignore_localhost):
                return self._vcr._original_urlopen(
                    pool, method, url, body, headers, *args, **kwargs
                )

            request = _build_request(method, url, pool, body, headers)
            matchers = _resolve_matchers(self._config.match_on, self._vcr._matchers)
            entry = core.find_match(request, self._entries, matchers, fast_fail=True)
            if entry is not None:
                return _response_from_entry(
                    entry, self._config.decode_compressed_response
                )

            if self._config.block_network:
                raise RuntimeError("Network blocked and no cassette match found")

            if self._config.record_mode == "none":
                raise RuntimeError("No cassette match found and record_mode='none'")

            return self._vcr._original_urlopen(
                pool, method, url, body, headers, *args, **kwargs
            )

        urllib3.connectionpool.HTTPConnectionPool.urlopen = wrapped_urlopen

    def _unpatch(self) -> None:
        if self._vcr._original_urlopen is None:
            return
        urllib3.connectionpool.HTTPConnectionPool.urlopen = self._vcr._original_urlopen
        self._vcr._original_urlopen = None


def use_cassette(path: str, config: VCRConfig | None = None) -> _CassetteContext:
    return VCR(config).use_cassette(path, config=config)


def _resolve_matchers(match_on: Iterable[str], custom: dict[str, Matcher]) -> list[Any]:
    resolved: list[Any] = []
    for name in match_on:
        matcher = custom.get(name)
        resolved.append(matcher if matcher is not None else name)
    return resolved


def _build_request(
    method: str,
    url: str,
    pool: urllib3.connectionpool.HTTPConnectionPool,
    body: Any,
    headers: dict[str, str] | None,
) -> core.Request:
    full_url = url
    if not url.startswith("http://") and not url.startswith("https://"):
        scheme = getattr(pool, "scheme", "http")
        host = getattr(pool, "host", "")
        port = getattr(pool, "port", None)
        netloc = _format_netloc(str(host), scheme, port)
        full_url = f"{scheme}://{netloc}{url}"

    body_text = _normalize_body(body)
    header_map = {str(k): str(v) for k, v in (headers or {}).items()}
    return core.Request(
        method=method.upper(), url=full_url, body=body_text, headers=header_map
    )


def _normalize_body(body: Any) -> str:
    if body is None:
        return ""
    if isinstance(body, bytes):
        return body.decode("utf-8", errors="replace")
    return str(body)


def _response_from_entry(
    entry: core.RecordEntry, decode_compressed_response: bool
) -> urllib3.response.HTTPResponse:
    headers = urllib3.response.HTTPHeaderDict(
        {key: ", ".join(values) for key, values in entry.response.headers.items()}
    )
    body_io = io.BytesIO(entry.response.body)
    return urllib3.response.HTTPResponse(
        body=body_io,
        status=entry.response.status,
        headers=headers,
        preload_content=False,
        decode_content=decode_compressed_response,
    )


def _should_ignore(
    url: str, pool: urllib3.connectionpool.HTTPConnectionPool, ignore_localhost: bool
) -> bool:
    if not ignore_localhost:
        return False
    full_url = url
    if not url.startswith(("http://", "https://")):
        scheme = getattr(pool, "scheme", "http")
        host = getattr(pool, "host", "")
        port = getattr(pool, "port", None)
        netloc = _format_netloc(str(host), scheme, port)
        full_url = f"{scheme}://{netloc}{url}"
    host = urlsplit(full_url).hostname or ""
    return host in {"localhost", "127.0.0.1", "::1"}


def _format_netloc(host: str, scheme: str, port: int | None) -> str:
    if port is None:
        return host
    default_port = 443 if scheme == "https" else 80 if scheme == "http" else None
    if default_port is not None and port == default_port:
        return host
    return f"{host}:{port}"
