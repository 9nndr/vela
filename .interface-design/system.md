# Vela Design System — Obsidian Aurora (Astryx-inspired)

> Informed by `meta/astryx` token discipline, `Dammyjay93/interface-design` craft & memory,
> `nextlevelbuilder/ui-ux-pro-max-skill` hierarchy, and `guanmo-ai/ui-moments` tactile motion.

## Direction
- **Identity:** Celestial obsidian studio glass — deep matte charcoal surfaces layered over slow-breathing album-tinted aurora gradients, never flat pitch-black boredom unless AMOLED mode is explicitly toggled.
- **Distinct from eXMusic:** Replaces standard Material 3 rectangular cards with sculpted pill geometry, asymmetric editorial "Quick Picks" hero deck, floating frosted dock navigation, tactile wave progress scrubbers, and spatial duet lyric typography.

## Color Tokens
- `--bg-void`: `#06070B` (AMOLED mode `#000000`)
- `--bg-surface`: `rgba(18, 21, 31, 0.72)`
- `--bg-surface-elevated`: `rgba(28, 33, 48, 0.84)`
- `--bg-glass`: `rgba(255, 255, 255, 0.06)`
- `--border-subtle`: `rgba(255, 255, 255, 0.09)`
- `--border-focus`: `rgba(138, 180, 255, 0.45)`
- `--text-primary`: `#F5F7FC`
- `--text-secondary`: `rgba(229, 234, 246, 0.68)`
- `--text-muted`: `rgba(200, 208, 228, 0.44)`
- `--accent-primary`: `#7C9CFF` (adapts dynamically to album art dominant hue)
- `--accent-secondary`: `#38E4AE` (aurora mint highlight for active word sync / live cache)
- `--accent-warm`: `#FF8E72` (liked heart / SponsorBlock marker)
- `--danger`: `#FF5D6C`

## Spacing & Shape
- Base unit: `4px` (`--sp-1: 4px`, `--sp-2: 8px`, `--sp-3: 12px`, `--sp-4: 16px`, `--sp-5: 20px`, `--sp-6: 24px`, `--sp-8: 32px`)
- Radii: `--r-sm: 10px`, `--r-md: 16px`, `--r-lg: 22px`, `--r-xl: 28px`, `--r-pill: 999px`
- Elevation: backdrop-filter blur (`18px`–`28px`), hairline inner top highlight `inset 0 1px 0 rgba(255,255,255,0.10)`.

## Typography
- Primary UI: `Plus Jakarta Sans` / `Inter` / system sans fallback with tight display tracking (`-0.025em`)
- Lyrics Display: Large semi-bold/bold (`26px`–`32px`, `line-height: 1.24`), active word gradient sweep, blurred inactive lines when `lyricsBlur` is enabled.
- Monospace (Stats for Nerds, timestamps, codec/itag): `JetBrains Mono` / `ui-monospace` with `font-variant-numeric: tabular-nums`.

## Motion Grammar (`ui-moments`)
- Spring curve (sheets, swipe snapback, miniplayer expand): `cubic-bezier(0.22, 1, 0.36, 1)`
- Tactile press: `scale(0.97)` over `110ms`
- Aurora ambient drift: slow `22s` alternate radial transform (GPU-only `transform` + `opacity`)
- Swipe gesture thresholds:
  - Right ≥ `64px` → Play Next (mint indicator)
  - Left ≥ `64px` → Enqueue (periwinkle indicator)
  - Deep Left ≥ `156px` → Remove / Hide (crimson indicator + Undo snackbar)
