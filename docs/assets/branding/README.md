# Pickforge Talanton brand assets

Brand v3 ("Marble and Ember") artwork for **Pickforge Talanton** (formerly PickCheck).
Plates use `#0A0A0B` dark backgrounds, `#E9E6DF` marble, and one `#FF7A1A` ember point per
image. All plate SVG typography (GFS Didot, Geist, Geist Mono) is outlined as `<path>`
geometry so GitHub renders it identically without host font fallbacks.

| File | Use |
|---|---|
| `talanton-lockup-horizontal.svg`, `talanton-lockup-horizontal.png` | README hero plate (`1280 × 640`, `#0A0A0B`): off-bleed Athena bust (`idle`, no ember), Didot title, one-line summary, and `56u` Athena portrait. |
| `talanton-stop-hook-mock.svg` | README stop-hook diptych (`1280 × 800`): Athena (`needs you`) facing an annotated `#E9E6DF` marble proof sheet with `talanton explain` marginalia and sum ledger (`20 > 15`). |
| `talanton-og-image.svg`, `talanton-og-image.png` | Open Graph and social preview plate (`1200 × 630`). |
| `pickforge-studio-footer.svg` | Studio colophon footer (`1280 × 280`): centered `111u` dithered Lasca, `Pickforge Studio`, and mono index. |
| `talanton-portrait.png` | Athena engraving for release pages. |
| `talanton-app-icon.svg`, `talanton-app-icon-{32,48,64,128,256,512,1024}.png` | Athena silhouette on `#0A0A0B` for avatars and package listings. |
| `talanton-favicon.svg`, `talanton-favicon-{16,24,32,48}.png`, `talanton-favicon.ico` | Favicon vector source and raster fallbacks. |
| `talanton-mark-128.svg`, `talanton-mark-512.png`, `talanton-mark-raster.png` | Athena silhouette on transparent ground. |
| `talanton-mark-mono.svg` | Monochrome Athena portrait for print or single-color use. |
| `talanton-mark-dither.svg`, `talanton-mark-dither-256.png` | 1-bit Bayer 4×4 dithered Athena portrait (`64×64` logical grid at `4u` pitch). |
| `talanton-athena-bust.svg`, `talanton-athena-bust.png` | Standalone Athena bust in 1-bit Bayer 4×4 dither (`360 × 432`, `3u` pitch, idle). |
| `talanton-lockup-stacked.svg`, `talanton-lockup-stacked.png` | Stacked lockup (`480 × 380`) with the Athena portrait. |
| `talanton-wordmark.svg`, `talanton-wordmark.png` | Didot wordmark (`600 × 190`). |

## Palette and grammar

- **Canvas:** `#0A0A0B` (ground), full-bleed plates with no card borders or gradients.
- **Marble:** `#E9E6DF` (statues, dithered marks, and annotated proof sheet); `#F2F2F3` (primary ink); `#8B8B93` (secondary ink).
- **Ember:** `#FF7A1A`, used at one point per image (the portrait dot in the hero and OG plates, Athena's rim plus `needs you` in the diptych, and the Lasca dot in the colophon).
- **Bust dither pitch:** `3u` square dot pitch (`shape-rendering="crispEdges"`), vector horizontal run-length paths.
