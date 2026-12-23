# Third-party notices

Pelta Comic Reader is licensed under the MIT License. See [LICENSE](LICENSE).

## Imported `pelta-core`

`crates/pelta-core` was imported from
[leonardobetti/pelta-cbr-linux](https://github.com/leonardobetti/pelta-cbr-linux)
and relicensed from AGPL-3.0-or-later to MIT by the sole copyright holder,
Leonardo Betti.

## Apache-2.0

The desktop shell links the GPUI stack from crates.io. Those crates are
licensed under the Apache License, Version 2.0:

- [`gpui`](https://crates.io/crates/gpui) 0.3.0 — Zed's GPU-accelerated UI
  framework ([zed-industries/gpui](https://github.com/zed-industries/gpui))
- [`gpui_platform`](https://crates.io/crates/gpui_platform) 0.3.0 — GPUI
  platform backends, including the Linux Wayland backend
- [`gpui-component`](https://crates.io/crates/gpui-component) and
  [`gpui-kit`](https://crates.io/crates/gpui-kit) — Apache-2.0 GPUI Kit
  crates from [longbridge/gpui-kit](https://github.com/longbridge/gpui-kit).
  PR-4 does not link them: both currently re-enable GPUI's default `x11`
  feature, and this Linux build is Wayland-only.

You may obtain a copy of the Apache License at
https://www.apache.org/licenses/LICENSE-2.0

## UnRAR

`pelta-core` reads CBR/RAR comics through [`unrar-ng`](https://crates.io/crates/unrar-ng),
which vendors the UnRAR source. The UnRAR license requires the following notice:

```
UnRAR source code may be used in any software to handle
RAR archives without limitations free of charge, but cannot be
used to develop RAR (WinRAR) compatible archiver and to
re-create RAR compression algorithm, which is proprietary.
Distribution of modified UnRAR source code in separate form
or as a part of other software is permitted, provided that
full text of this paragraph, starting from "UnRAR source code"
words, is included in license, or in documentation if license
is not available, and in source code comments of resulting package.
```

## RAR test fixtures

`tests/fixtures/archive/tiny-rar3.cbr`, `tiny-rar5.cbr`, and
`tiny-rar3-locked.cbr` come from
[ssokolow/rar-test-files](https://github.com/ssokolow/rar-test-files)
and are dedicated to the public domain under CC0.
