# Brand assets — Sifr / صفر

This directory carries the [Sifr brand kit](https://sifr.is-a.dev/brand) (v1.0.0)
files that fit this repository. Full kit: `sifr-brand-media-kit.zip`
(SHA-256 `7e47d8fc9bd30f1bddb1cea8e76a1b47c046ab49e15f498a8ce8172858144e43`),
extracted as `sifr-brand-media-kit/` with the brand manual
(`sifr-brand-manual.pdf`), profile pictures, social banners, 3D renders and
templates.

| File | What it is |
| --- | --- |
| `product.svg` / `product.png` | the `barehttp` emblem from the kit (`projects/barehttp.svg`) — the mark this project's READMEs display. |
| `lockup-horizontal-light.svg` / `lockup-horizontal-dark.svg` | Bilingual SIFR \| صفر lockup, shown in the README footer via a `prefers-color-scheme` `<picture>` |
| `sifr-lockup-bilingual-light.svg` / `sifr-lockup-bilingual-dark.svg` | Same lockup, kit filenames |
| `sifr-mark-primary.svg` / `sifr-mark-dark.svg` | SIFR origin vertex mark |
| `tokens/sifr-tokens.css` / `tokens/sifr-tokens.json` | Design tokens (`--sifr-*` CSS variables; W3C DTCG JSON): paper `#F7F6F2`, ink `#0D0F17`, ultramarine `#2346F5`, verdigris `#008484`, amber `#F59E0B`, cinnabar `#DC3522`, with dark-scheme variants |

Usage: `product.svg` at 64 px in README headers; the lockup `<picture>` in
README footers; tokens for any docs site, UI or TUI theme derived from this
project. Do not redraw the marks — copy from the kit.
