# pyvcrs

Fast VCR-style request matching powered by Rust, with a small Python wrapper that
patches urllib3. The Rust core handles cassette parsing and matcher evaluation,
while the Python layer integrates with requests/urllib3 and exposes configuration.

## Requirements

- Python 3.11+
- A built wheel or editable install via maturin/uv

## Install (editable)

```bash
uv pip install -e .
```

## Quick start

```python
import os
import requests

from pyvcrs import VCR, VCRConfig


def etherscan_matcher(r1, r2):
    return r1.host() == r2.host()


record_mode = "once" if "RECORD_CASSETTES" in os.environ else "none"
config = VCRConfig(
    record_mode=record_mode,
    decode_compressed_response=True,
    ignore_localhost=True,
    block_network=True,
    match_on=["etherscan_matcher"],
)

vcr = VCR(config)
vcr.register_matcher("etherscan_matcher", etherscan_matcher)

with vcr.use_cassette("example.yaml"):
    response = requests.get(
        "https://api.etherscan.io/v2/api?action=eth_getTransactionByHash&chainid=1&module=proxy&txhash=0xa99ce12e628620861215c88ee2c51f6c0468442dfe0504c9e5f2c918cf63fc8c"
    )
    print(response.status_code)
```

## Configuration

`VCRConfig` fields:

- `record_mode`: `"none"`, `"once"`, `"new_episodes"`, `"all"` (recording support is
  not implemented yet; non-`none` falls through to real requests).
- `decode_compressed_response`: passed to urllib3 response decoding.
- `ignore_localhost`: skip intercepting localhost/127.0.0.1/::1.
- `block_network`: raise if no cassette match (hard guarantee no external calls).
- `match_on`: list of matcher names. Built-ins include: `method`, `uri`, `headers`,
  `body`, `scheme`, `host`, `port`, `path`, `query`.

## Custom matchers

Register custom matchers and reference them by name in `match_on`:

```python
from pyvcrs import VCR

def my_matcher(r1, r2):
    return r1.method == r2.method and r1.host() == r2.host()

vcr = VCR()
vcr.register_matcher("my_matcher", my_matcher)
```

## Rust core

The native module is `pyvcrs_core`. It exposes:

- `Request`, `Response`, `RecordEntry`
- `load_cassette(path)`
- `request_matches(r1, r2, matchers, fast_fail=False)`
- `find_match(request, entries, matchers, fast_fail=False)`

The Python package re-exports these from `pyvcrs`.
