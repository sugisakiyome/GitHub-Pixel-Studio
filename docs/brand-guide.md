# GitHub Pixel Studio brand kit

## Brand concept

**A contribution calendar becomes a canvas.** The mark pairs a framed pixel field with four rising green cells and a small cursor. It reads as both a calendar fragment and a pixel editor. The design is original and avoids GitHub’s Octocat or official-product cues.

## Assets

- `assets/logo/logo-mark.svg` — square icon for the app header, favicon source, social avatar and README details.
- `assets/logo/logo-lockup-light.svg` — horizontal wordmark for light surfaces.
- `assets/logo/logo-lockup-dark.svg` — matching wordmark with light type for dark surfaces.
- `assets/screenshots/editor.png` — current editor hero screenshot from the project.
- `assets/features/*.gif` — six feature demonstrations. Draw, layers and save/restore were re-recorded from a clean localhost editor tab at a compact viewport. The GIFs show the changing editor state and omit browser chrome. Image conversion, text/patterns and contribution planning reuse existing project captures with sample data.

The SVGs use only vector paths and flat colors. The square mark has a dark, self-contained tile, so it works on both GitHub themes and stays distinct at small sizes. Use the mark alone for 16–32 px icons; use the lockup above 320 px wide. Keep clear space around the tile equal to one pixel-cell width. Do not add an Octocat, gradient, drop shadow or extra cursor decoration.

## Color system

| Role | Hex | Use |
|---|---|---|
| Contribution green | `#39D353` | Active pixels and primary actions |
| Canvas ink | `#111820` | Icon tile and dark editor surfaces |
| Panel | `#18232D` | Raised panels |
| Grid neutral | `#263541` | Empty contribution cells |
| Frame | `#607080` | Canvas outline |
| Light text | `#F4F7FA` | Text on dark surfaces |
| Muted text | `#526273` | Tagline and supporting copy |

## README system

Use English as the canonical `README.md` and a full Simplified Chinese translation in `README.zh-CN.md`. Keep the language switch immediately beneath the badge row. Both files share the hero screenshot, the two-column animated feature table, installation commands, architecture notes, release caveats, license and contact links. Keep technical names and version numbers identical across languages.

The gallery uses one short demonstration per cell. Provide descriptive alt text and a short benefit statement. Contribution planning is labeled as a sample-data preview; all generated Git publication remains manual. The current workspace is version `0.1.0`, license `AGPL-3.0-only`, and has no tagged GitHub release. The status badge says active development. The dynamic CI badge links to the actual workflow; there is no static green pass badge, release badge or stars count. The preview image is a feature-only board made from editor screenshots; it contains no browser toolbar or address bar. Add a public email address before publication.

## Contact

- GitHub: `https://github.com/sugisakiyome`
- X: `https://x.com/sugisaki_yome`
- Email: deliberately left as a publication placeholder until the maintainer supplies a public address.
