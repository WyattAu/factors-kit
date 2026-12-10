#!/usr/bin/env python3
"""D-04: parse the Fama-French daily factors ZIP + a fredgraph CSV into
estate.data envelopes (quant.factors.v1 / quant.rates.v1), stored as
basis points (percent x 100 as i64) per the N-01 representation policy.

Usage: ingest_factors.py <ff-daily.zip> <fred-csv> <out-dir>
"""
import json, sys, zipfile, datetime, pathlib

MISSING = {"-99.99", "-999"}
OUT = pathlib.Path(sys.argv[3])
OUT.mkdir(parents=True, exist_ok=True)
now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

def bp(pct):
    return int(round(pct * 100))

# --- Fama-French daily factors ------------------------------------------
with zipfile.ZipFile(sys.argv[1]) as z:
    lines = z.open(z.namelist()[0]).read().decode("utf-8", "replace").splitlines()

start = next(i for i, l in enumerate(lines) if l.startswith(",Mkt-RF"))
days = []
for l in lines[start + 1:]:
    parts = [p.strip() for p in l.split(",")]
    if not parts[0].isdigit():
        break  # copyright trailer
    date = int(parts[0])
    vals = [float(p) for p in parts[1:5]]
    if any(v in (-99.99, -999.0) for v in vals):
        continue
    days.append({"date": date, "mkt_rf": bp(vals[0]), "smb": bp(vals[1]),
                 "hml": bp(vals[2]), "rf": bp(vals[3])})

ff_env = {"fmt": "estate.data", "ver": 1, "kind": "quant.factors.v1", "updatedAt": now,
          "data": {"name": "ff-daily", "days": days}}
(OUT / "ff-daily.json").write_text(json.dumps(ff_env, separators=(",", ":")))
print(f"ff-daily: {len(days)} days ({days[0]['date']}..{days[-1]['date']})")

# --- FRED rates ----------------------------------------------------------
rates = []
for i, l in enumerate(open(sys.argv[2]).read().splitlines()[1:]):
    parts = l.split(",")
    if len(parts) < 2 or parts[1] in ("", "."):
        continue
    date = int(parts[0].replace("-", ""))
    rates.append((date, bp(float(parts[1]))))

r_env = {"fmt": "estate.data", "ver": 1, "kind": "quant.rates.v1", "updatedAt": now,
         "data": {"name": "DGS3MO", "points": rates}}
(OUT / "dgs3mo.json").write_text(json.dumps(r_env, separators=(",", ":")))
print(f"DGS3MO: {len(rates)} points ({rates[0][0]}..{rates[-1][0]})")
