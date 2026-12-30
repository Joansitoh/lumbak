# Themes of the quick settings

In every theme the panel is lumbak's: the same letters, corners and sizes. A theme changes its colours, may draw something faint on its
ground, and chooses which of a few forms its buttons and its sliders have. It is one file, `crates/core/themes/<id>.toml`, and nothing
else: no code. Which tiles there are, and in what order, is the user's. The accent and how dark the panel is can be changed by the user
over any theme.

To add one: write the file, add its line to `FILES` in `crates/core/src/looks/theme.rs`, and look at it:

```
cargo test --no-run -p lumbak                                          (once)
pwsh scripts/theme.ps1 crates/core/themes/<id>.toml -Out x.png -All    (as it opens, edited, and two of its subviews)
```

It says what is wrong in the file, if anything is, and tries everything with it. Nothing has to be compiled again to try a change.

## What makes a good one

1. **One idea.** Its `about` says it in a few words: a time of the day, a place, a colour that everybody knows.
2. **Few colours.** A ground, a card one step lighter, one accent, two inks; at most a second colour for the sliders. The ground takes a
   hint of the accent's hue or of its opposite: a pure grey looks unfinished. A card must be told from the ground, and what is on from what is
   off, at a glance and also by who doesn't see colours well.
3. **Letters that are read.** `ink` 4.5 to 1 and `dim` 3 to 1 at the least (it is checked); aim for 7 and 4.5.
4. **It is still lumbak.** Beside the taskbar it looks like a part of it. If it looks like another program, it is too much.

A palette that everybody knows is fine (say whose it is in a comment); another program's panel copied is not.

## What it can say

A line for each, `key = value`. What isn't said is as in lumbak's own theme. A colour is `"#rrggbb"` or `"#rrggbbaa"`.

| Key | Values | |
|---|---|---|
| `name`, `name_es` | up to 18 letters | |
| `about`, `about_es` | up to 44 letters | what is special in it |
| `accent` | colour | without it, the user's own |
| `ground`, `ground_to` | colour | the panel, from its top to its foot. Not solid, the glass shows through: `fa` hardly, `c0` a lot. Without it, only the glass |
| `pattern`, `pattern_ink` | `none dots stars rain waves leaves` | drawn on the ground; very faint, or it is noise |
| `card` | colour | behind the tiles |
| `ink`, `dim` | colour | names, and the rest |
| `icons` | list of colours | the icons that are off take them in turn |
| `order` | list | `"wide" "sliders" "small"` in any order, and `"foot"` at the end |
| `wide` | `beside circle above` | the name at the icon's side; the same with the icon in a circle, which is what lights up; or the name at the foot of a higher card |
| `small` | `under within icon` | the name under the box; in it; or none |
| `sliders` | `bar block pillar` | a thick bar; a box that fills; or one that stands and fills up, beside the small tiles (`small` right after `sliders`, and `within` or `icon`) |
| `sliders_fill`, `sliders_rest` | colour | what is filled (without it, the accent) and what isn't |

How big each of those forms is, is in `Tiles::of` (`crates/core/src/looks/theme.rs`) and is the same for all.
