from __future__ import annotations

import requests

from pyvcrs import Request, VCR, VCRConfig, find_match, load_cassette


def host_matcher(r1: Request, r2: Request) -> bool:
    return r1.host() == r2.host()


def main() -> None:
    entries = load_cassette("example.yaml")

    request = Request(
        method="GET",
        url="https://api.etherscan.io/v2/api?action=eth_getTransactionByHash&chainid=1&module=proxy&txhash=0xa99ce12e628620861215c88ee2c51f6c0468442dfe0504c9e5f2c918cf63fc8c",
        body=None,
        headers={
            "Accept": "*/*",
            "User-Agent": "rotki/1.38.5.dev464+gb835cba1d",
        },
    )

    matchers = ["method", "uri", host_matcher]
    entry = find_match(request, entries, matchers, fast_fail=True)
    if entry is None:
        print("No match found")
        return

    print("Matched status:", entry.response.status)
    print("Response headers:", entry.response.headers.get("Content-Type"))
    print("Response body size:", len(entry.response.body))

    vcr = VCR()
    vcr.register_matcher("etherscan_matcher", host_matcher)
    config = VCRConfig(
        record_mode="none",
        decode_compressed_response=True,
        ignore_localhost=True,
        block_network=True,
        match_on=["method", "uri", "etherscan_matcher"],
    )
    with vcr.use_cassette("example.yaml", config=config):
        response = requests.get(request.url, headers=request.headers, timeout=10)
        print("Requests status:", response.status_code)
        print("Requests body size:", len(response.content))
        print("Requests body preview:", response.text[:200])


if __name__ == "__main__":
    main()
