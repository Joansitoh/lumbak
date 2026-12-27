# Themes of the quick settings

A theme is one file, `crates/core/themes/<id>.toml`, and nothing else: no code. It says how the quick settings' panel is arranged and
painted. Which tiles there are, and in what order, is the user's. The accent and how dark the panel is can be changed by the user over
any theme.

To add one: write the file, add its line to `FILES` in `crates/core/src/theme.rs`, and look at it:

```
cargo test --no-run -p lumbak                                          (once)
pwsh scripts/theme.ps1 crates/core/themes/<id>.toml -Out x.png -All    (as it opens, edited, and two of its subviews)
```

It says what is wrong in the file, if anything is, and tries everything with it. Nothing has to be compiled again to try a change.

## What makes a good one

1. **One idea.** Its `about` says it in a few words, and somebody who sees the panel would say the same. A palette alone is not an idea:
   its shapes, its sliders and its order say it too.
2. **One thing leads.** The first you see is one: two big cards, a dial, a number. The rest is quieter.
3. **Big and bold enough.** The panel is seen from an arm's length for a second. Icons of 20 to 28 px and names of 15 to 17 in the wide tiles,
   `weight = "bold"`. Thin and small is a choice of a theme that is about air, not a default.
4. **Air inside.** `pad` from 14 to 18 in a card of 90 px or more. Nothing touches its edge. The gap between cards is smaller than the
   air inside them.
5. **Corners go together.** What is inside has smaller corners than what holds it: the panel's are 26 or so, a card's 16 to 26, less if
   the theme is about square things, and then all are.
6. **Few colours.** A ground, a card one step lighter, one accent, two inks. The ground takes a hint of the accent's hue or of its opposite: a pure
   grey looks unfinished. A card must be told from the ground, and what is on from what is off, at a glance and also by who doesn't
   see colours well.
7. **Letters that are read.** `ink` 4.5 to 1 and `dim` 3 to 1 at the least (it is checked); aim for 7 and 4.5.
8. **It holds.** Its names are whole in the pictures, a row that isn't full looks meant, and the panel is not higher than about
   800 px at 100 % with 4 wide tiles, 9 small ones and 2 sliders.

It is ours: a palette that everybody knows is fine (say whose it is in a comment); another program's panel copied is not.

## What it can say

A line for each, `key = value`. What isn't said is as in lumbak's own theme. A colour is `"#rrggbb"` or `"#rrggbbaa"`. Sizes are px at 100 %.
The panel is 360 wide.

| Key | Values | |
|---|---|---|
| `name`, `name_es` | up to 18 letters | |
| `about`, `about_es` | up to 44 letters | what is special in it |
| `accent` | colour | without it, the user's own |
| `ground`, `ground_to` | colour | the panel, from its top to its foot. Not solid, the glass shows through: `fa` hardly, `c0` a lot. Without it, only the glass |
| `pattern`, `pattern_ink` | `none dots grid lines stars rain waves leaves` | drawn on the ground; very faint, or it is noise |
| `card` | colour | behind tiles and sliders |
| `line`, `line_px` | colour, 0–3 | around the cards |
| `ink`, `dim` | colour | names, and the rest |
| `icons` | list of colours | the icons that are off take them in turn |
| `font` | `own mono serif technical hand` | |
| `weight` | `light normal bold heavy` | of the letters and the icons |
| `case` | `same upper lower` | |
| `edge`, `gap`, `apart` | 6–24, 0–16, 0–28 | from the panel's edge, between two things, between two sections |
| `order` | list | `"wide" "sliders" "small"` in any order, and `"foot"` at the end |
| `status` | `none line number` | the battery over everything, or the time in a PC without one; as a big number |
| `foot` | `row spread` | |

The tiles, `wide` and `small`, have the same keys (`wide_high`, `small_high`…):

| Key | Values | |
|---|---|---|
| `wide`, `small` | `beside above within under icon line` | the name at the icon's side; under it at the card's foot; both in the middle; under the box; no name; a row with how it is at the end |
| `_columns` | 1–2 beside and above, 1 line, up to 4 within and under, up to 6 icon | |
| `_high` | 28–140 | |
| `_round` | 0–60 | as much as half its height: a circle or a pill |
| `_ground` | `card group none` | a card each, one for all, or none |
| `_lit` | `box icon words` | what takes the accent when it is on |
| `_circle` | 0–60 | the circle its icon is in |
| `_icon`, `_text`, `_state` | 12–34, 10–22, 9–18 | sizes of the icon, the name, and how it is |
| `_pad` | 6–26 | the air inside |
| `_arrow` | `true false` | the mark of what it opens. Without it, a click on a wide one opens it |
| `_title` | `own thing` | "Wi-Fi" over the network's name, or the network's name over "Wi-Fi" |

The sliders:

| Key | Values | |
|---|---|---|
| `sliders` | `bar block line notches ruler dial pillar` | a thick bar; a box that fills; a thin line; a row of notches; a ruler; a dial; one that stands and fills up, beside the small tiles (`small` right after `sliders`, as many columns, `icon` or `within`) |
| `sliders_columns` | 1; 2 for notches and dials; `small_columns` for pillars | |
| `sliders_high`, `sliders_thick` | 28–200, 2–60 | the whole, and its bar |
| `sliders_round`, `sliders_ground` | as a tile's | |
| `sliders_icon`, `sliders_text`, `sliders_pad` | 12–34, 10–48, 6–26 | |
| `sliders_fill`, `sliders_rest` | colour | what is filled (without it, the accent) and what isn't |
| `sliders_mixer` | `under beside none` | the button of the volume mixer: its own row, a small one beside the volume, or none (the Sound tile opens it too) |
