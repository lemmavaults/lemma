# Lemma brand kit: 01 Coin

The mark is a round reeded coin on a 32 x 32 pixel grid. It holds a cream pixel L, with an oxblood QED block in the crook of the L.

## Palette

| Hex | Role |
| --- | --- |
| `#141311` | Ink. Wordmark and text on paper. Inner groove of the coin. |
| `#3B3934` | Dark. Coin field, shadow reeds. |
| `#7A756B` | Mid. Continuous outer ring of the coin. Muted ".vault" on paper. |
| `#A9A396` | Light. Lit reeds, struck shadow of the L. |
| `#F1ECE1` | Cream. The L. Wordmark on near-black. |
| `#8E2F2A` | Oxblood. The QED block, and the small bullet and corner ticks. The only accent. |
| `#0E0D0B` | Near-black background. |
| `#F0ECE3` | Warm paper background. |

Supporting text tones carried over from the previous round, used only for type, never in the mark:

| Hex | Role |
| --- | --- |
| `#8C877C` | Muted ".vault" on near-black. |
| `#9A958A` | Small labels and the subtitle on near-black. |
| `#6E695F` | Small labels and the subtitle on paper. |

No tone was added for the rim fix. The outer ring uses the existing mid `#7A756B`, and the shadow grooves were lifted from ink to the existing dark `#3B3934`.

### Dark and light usage

- On near-black: cream wordmark, `#8C877C` for ".vault", `#9A958A` for labels.
- On paper: ink wordmark, `#7A756B` for ".vault", `#6E695F` for labels.
- Use `lockup-dark.*` on dark backgrounds and `lockup-paper.*` on light backgrounds.

### Measured contrast (WCAG relative luminance)

| Text | Background | Ratio |
| --- | --- | --- |
| Cream `#F1ECE1` | Near-black `#0E0D0B` | 16.49:1 |
| Muted `#8C877C` | Near-black `#0E0D0B` | 5.43:1 |
| Label `#9A958A` | Near-black `#0E0D0B` | 6.51:1 |
| Ink `#141311` | Paper `#F0ECE3` | 15.75:1 |
| Muted `#7A756B` | Paper `#F0ECE3` | 3.89:1 |
| Label `#6E695F` | Paper `#F0ECE3` | 4.63:1 |
| Oxblood `#8E2F2A` | Near-black `#0E0D0B` | 2.40:1 |
| Oxblood `#8E2F2A` | Paper `#F0ECE3` | 6.88:1 |

The muted ".vault" on paper is 3.89:1. It passes AA for large text (3:1) but not for normal text (4.5:1), so keep it at wordmark size and do not use it for body copy. Oxblood is a graphic accent, not a text color on near-black.

## Fonts

- Wordmark, labels and code: IBM Plex Mono (SIL Open Font License). "lemma" is Medium, ".vault" and labels are Regular. All type in the kit is outlined to paths.
- Recommended UI body font: IBM Plex Sans (SIL Open Font License). It shares the Plex skeleton with the mono, so body text and labels sit together without looking mismatched.

## Clear space

Keep clear space of at least 1/4 of the coin width on every side of the mark and the lockup.

## Minimum sizes

- Coin at 16 px: use the favicon variant (`favicon-16.png`, or the 16 px frame in `favicon.ico`). It has a solid ring with no reeds.
- Coin at 24 px: smallest size for the full reeded mark. 24 is not an integer multiple of 32, so where possible use 32 px instead.
- Lockup: 120 px wide minimum.

## Pixel-art rule

Always scale the coin by integer multiples (1x, 2x, 3x and so on) with nearest-neighbor sampling. Never smooth-scale it, and never let a browser or editor resample it with smoothing. In CSS use `image-rendering: pixelated`.

## Do

- Use the supplied files as they are.
- Put the dark versions on near-black and the paper versions on warm paper.
- Use the simplified favicon at 16 px and 48 px.
- Keep the oxblood QED block as the only accent.

## Don't

- Don't recolor the coin, add gradients, glows or shadows, or smooth the pixel edges.
- Don't remove the outer ring or darken the shadow grooves back to ink.
- Don't stretch, rotate or outline the mark.
- Don't set the wordmark in another typeface, or change the case of "lemma.vault".
- Don't place text inside the avatars. They contain only the coin.
- Don't place other elements inside the clear space.

## Files

| File | What it is |
| --- | --- |
| `mark.svg` | Transparent master, 32 x 32 grid, rects, crispEdges. |
| `mark-512.png` | Transparent mark, 512 x 512. |
| `favicon.svg` | 32 x 32 simplified mark, solid ring without reeds. |
| `favicon.ico` | 16, 32 and 48 px frames. 16 and 48 come from the simplified 16 px drawing, 32 from the simplified 32 px drawing. |
| `favicon-16.png`, `favicon-32.png`, `favicon-48.png` | Pixel-snapped favicon PNGs, transparent. |
| `apple-touch-icon.png` | 180 x 180, opaque near-black, coin at 5x. |
| `icon-192.png`, `icon-512.png` | App icons, transparent, coin at 6x and 16x. |
| `icon-maskable-512.png` | 512 x 512, opaque near-black, coin at 12x (384 px), inside the 409 px safe circle. |
| `site.webmanifest` | Name Lemma, theme and background `#0E0D0B`. |
| `avatar-dark-1024.png`, `avatar-paper-1024.png` | 1024 x 1024, RGB, no alpha, coin only, inside the inner 64%. |
| `lockup-dark.svg`, `lockup-paper.svg` | Lockup masters, outlined type. |
| `lockup-dark.png`, `lockup-paper.png` | Lockup at 2x, transparent. |
| `x-banner-dark-1500x500.png`, `x-banner-paper-1500x500.png` | X banners and their SVGs. |
| `og-image-dark-1200x630.png`, `og-image-paper-1200x630.png` | Open Graph images, RGB, no alpha. |
| `preview.png` | Overview of the kit. |

## HTML head

```html
<link rel="icon" href="/favicon.ico" sizes="16x16 32x32 48x48">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="icon" href="/favicon-32.png" type="image/png" sizes="32x32">
<link rel="apple-touch-icon" href="/apple-touch-icon.png" sizes="180x180">
<link rel="manifest" href="/site.webmanifest">
<meta name="theme-color" content="#0E0D0B">
<meta property="og:title" content="lemma.vault">
<meta property="og:description" content="formally verified in lean 4">
<meta property="og:image" content="/og-image-dark-1200x630.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:image" content="/og-image-dark-1200x630.png">
```
