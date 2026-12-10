# factors-kit

Factor and macro rate series for the WyattAu quant stack:
**Fama-French daily factors** (Mkt-RF, SMB, HML, RF) and FRED rates as
estate.data envelopes, with last-known-forward window alignment for
regression inputs (the A-03 factor-regression data path).

Percent values are stored as **basis points in i64** — integer storage
on the money-adjacent path, exact for two-decimal percent inputs.

Part of the [WyattAu](https://github.com/WyattAu) quant stack.
`#![no_std]` + `alloc` core; `json` feature adds the estate.data codec.

## Ingestion

`scripts/ingest_factors.py <ff-daily.zip> <fred.csv> <out-dir>` parses
the Dartmouth daily-factors ZIP and a fredgraph CSV into envelopes
(`kind: quant.factors.v1` / `quant.rates.v1`).
