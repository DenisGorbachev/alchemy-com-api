# package alchemy-com-api

Alchemy API client.

- Must enable `api-client` package profile (so that `AGENTS.md` includes `.agents/api.md`).
- Must send API key in `Authorization` header (so that URLs, errors don't contain it).
- Must limit requests by compute units.
- Must retry rate-limited requests.
- Must return API data unconverted (callers convert it).
- Must yield every fetched page.
- Must return an error instead of requesting a repeated page key.
- Must have requests:
  - JSON-RPC call with caller-supplied method, params, result type.
  - `alchemy_getAssetTransfers` (typed, paginated).
  - Tokens By Address (typed, paginated).
