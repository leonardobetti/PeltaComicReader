# Third-party notices

Pelta Comic Reader is licensed under the MIT License. See [LICENSE](LICENSE).

## Imported `pelta-core`

`crates/pelta-core` was imported from
[leonardobetti/pelta-cbr-linux](https://github.com/leonardobetti/pelta-cbr-linux)
and relicensed from AGPL-3.0-or-later to MIT by the sole copyright holder,
Leonardo Betti.

## Apache-2.0 (reserved)

This section is reserved for GPUI / `gpui-kit` notices, to be added in PR-4.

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
