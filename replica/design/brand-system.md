# Violet Auth — visual system

## Brand direction

The product name remains **Violet Auth**, but the visual identity is intentionally emerald green, not violet. The supplied VA monogram is the brand mark. Gold is a restrained secondary accent inspired by its outline.

## Color roles

| Role | Value | Usage |
|---|---|---|
| Background | #052F25 | Main app and splash canvas |
| Elevated background | #073629 | Splash logo field |
| Surface | #0C4031 | Account cards |
| Raised surface | #104B38 | Subtle emphasis |
| Border | #1B5A45 | Card outlines |
| Primary text | #F1F6F3 | Main labels |
| Muted text | #B6C9BF | Supporting copy |
| Subtle text | #8EAA9C | Footnotes |
| Accent | #13845E | Primary action |
| Bright accent | #36D6A0 | Active state and glow |
| Gold | #E6C56D | Monogram and brand highlights |
| Muted gold | #B89542 | Secondary decorative line |

## Splash screen

- Full-screen deep emerald background.
- Centered VA monogram treatment; no wordmark baked into the app icon asset.
- Soft emerald halo and gold outline pulse.
- Wordmark and “AUTHENTICATION” descriptor are UI text, not part of the icon.
- Automatic transition to the home screen after approximately 2.1 seconds.
- Fade transition is 520 ms; ambient pulse is approximately 1 second.
- Slint's animation engine respects Android's Remove animations accessibility setting.

## App icon

The supplied source artwork contains a centered VA monogram above a wordmark and descriptor. The icon-only derivative crops to the monogram and places it on a square deep-emerald field. Keep the wordmark out of launcher icons because small icon sizes make it illegible.

## Component direction

- Account cards: deep green surfaces, fine green borders, generous spacing.
- Primary action: emerald fill with bright emerald border.
- OTP digits: high-contrast near-white, tabular numerals, large display size.
- Gold is decorative/brand-only, not the main action color.
- Avoid violet UI accents despite the product name.

## Accessibility

Text contrast must be checked on final rendered colors. Gold is not used for long body copy. Motion is decorative and must remain nonessential; the app must remain understandable with Android animations disabled.


## Implementation status — 2026-12-31

The emerald/gold visual direction is reflected in Android resources and the Slint UI scaffold. The launcher mark remains a vector approximation of the VA monogram rather than a verified final crop of supplied artwork. Splash animation is authored but its appearance and timing have not been verified on a physical device or emulator. The UI is still summary-oriented; the full account-card design above remains a design target.
