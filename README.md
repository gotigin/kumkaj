# Kumkaj

Kumkaj (kumkaj.com) — brand site for Gotigin’s family of concrete business
operating system apps.

This repository is the **brand website workspace only**. Product apps live in
their own repos:

- [gotigin/khaynjo](https://github.com/gotigin/khaynjo)
- [gotigin/moklanjo](https://github.com/gotigin/moklanjo)
- [gotigin/kirano](https://github.com/gotigin/kirano)
- [gotigin/tabiyat](https://github.com/gotigin/tabiyat)

## Quick start

```bash
./scripts/setup-makepad.sh             # Makepad 2 at the pinned commit + patches/makepad → vendor/makepad
./sites/kumkaj/scripts/run-web.sh      # kumkaj.com in the browser, http://127.0.0.1:8010
```

`run-web.sh`, `preview-web.sh` and `deploy-firebase.sh` build the wasm with
`cargo-makepad` from **`vendor/makepad-full`** — a full Makepad checkout that is
not committed and that `setup-makepad.sh` does not create.

## Checks

```bash
./scripts/check-dev-prod-split.sh      # local pages use local services, the real domain production
./scripts/check-language-parity.sh     # the full language catalogue: chips, picker, tables
./scripts/check-ui-translations.sh     # every language pack has every text
cargo test -p kumkaj-site
```

The scripts here act on kumkaj.com only. Tooling for the apps (packaging,
certification, cloud smoke tests) is in the product repositories.

History before 2026-12-13 is in the old shared workspace,
[gotigin/kumkaj-monorepo](https://github.com/gotigin/kumkaj-monorepo).
