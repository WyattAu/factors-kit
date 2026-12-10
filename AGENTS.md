# AGENTS.md — factors-kit

Factor and macro rate series (D-04 of the quant workshop). L0 estate kit.

## Hard rules

1. Values are **basis points in i64** (`BP_SCALE = 10_000`). No floats
   in stored data; conversion happens once at the ingest boundary.
2. Dates are `YYYYMMDD` i64 keys (the Fama-French native form). Keep
   them ascending and unique — duplicates are a spec violation.
3. Alignment carries the last known rate forward; never interpolate.
4. CI is the shared rust-kit workflow, tier a.

## Known traps

- The Dartmouth daily ZIP has header prose above the CSV header and a
  copyright trailer below — parse between them, and treat -99.99 /
  -999 as missing markers at ingest (never store them as data).
- GitHub create-tree rejects EMPTY tree arrays (tape-kit trap).
