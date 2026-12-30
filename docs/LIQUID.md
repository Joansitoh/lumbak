# The liquid look

A glass has one of two looks, `Look::Glass` (the blur, the default) and `Look::Liquid`: thick glass, like the
controls of today's phones. What is behind is blurred just enough to read what is over it; in the middle it is seen straight, and near
the edge it is bent. `glass.look(&screen, look)` changes it at any time. It is seen in
`cargo run -p lumbak-compose --example looks` (`--backdrop` puts something behind, `--text` writes on the glasses).

**It looks the same at every moment**: still, sliding with its row, growing into a panel, turned back half way, lent, fading away. There is no other way
of drawing it for while it moves, so there is nothing to change to and back, and nothing that blinks. The tests in `lens.rs` hold it to that, frame
by frame against a glass that is still there: `a_glass_on_its_way_looks_as_one_that_is_there`, `the_rim_never_dips_…`, `its_corners_are_alike`, `it_leaves_with_its_edge`.
At rest nothing is drawn (`pace.rs`).

The compositor does all of it, as the blur: no device of ours, no picture taken, no graphics driver in the process. It refuses the ways
one would try first (build 26300): the displacement map ("Unsupported effect type"), custom shaders, and a transform on a backdrop
brush. What it takes is a live picture of each window behind, as `Thumb`'s, and a map told inside an effect.

**What it is made of:**

- *What is behind* (`behind.rs`): live pictures of the windows on a visual of no window, one such for each monitor. Which there are and
  where is asked on a thread of its own, only while there is liquid glass to be seen, and told to whoever draws when it changes. While the
  glasses are still, a window that is behind none of them is left out, so the one that ends just over the bar costs nothing.
- *Its piece* (`bend.rs`), for each glass: a surface of the piece of the monitor behind it and 6 px more (in steps of 64: a new size is a
  new surface); that blurred, and its light held, by one effect; and a surface of that. **The piece holds still while the glass goes over it**: it is told at once as big
  as all the way the glass will take, and is drawn and blurred once. With a piece that went with the glass, all of it was taken and blurred
  again at each frame, and a big menu that opened lost half of its frames. **One brush shows it to all the parts of the glass**, and where each looks is a property of its effect
  (`One.TransformMatrix`). With a brush each, Windows draws the surface again for every one: 44 % of the graphics card and not 6.
- *The edge* is that seen at three levels, each shrunk a bit more, one coming in over the other as steep as the edge is at each px. What is seen is
  blurred, and half of a blurred picture over the same a bit further is the one half way, as long as they are no more than some three deviations of the blur apart: so
  three levels do what takes a hundred rings with hard ends. How steep it is at each px is painted once (`Tools::edge`, small), and a nine-grid brush makes it
  as big as the glass. All three are in one effect (`effect::edge`), with the parted colours and the glow: red is seen 26 % less far in and blue 26 % further, and it is up to 1.6 times as bright.
- *It has three parts*: its two ends shrink around their own middle, and what is between them only across, so a line that goes under a
  pill stays straight. For a bar at a side, turned. So a glass is 12 visuals (and one on no window), three of them with an effect to be drawn at each frame.
- *It goes with its glass by expressions*: the numbers of the glass say where the surface looks, how wide the edge is and what each level shows.
  So the bend is never late, and nothing of ours runs while a glass moves. What is told once more, when it has stopped, is how much room it needs
  and which windows are behind it (`lens.rs`).
- *The light*: a thin line on the edge. If it is chosen, the edge near the pointer
  shines more (`Screen::light`): a round gradient on the same line, whose middle is where the pointer is, by an expression; with no pointer over us it is still.
- *The shadow* is a small one, painted once: a nine-grid brush keeps its corners and makes its sides longer. A glass of less than 24 px has as much less of it, so a panel
  that comes out of a line doesn't begin with a whole one.
- *Two pills that run together* are two of those edges in one glass, cut where they meet (`Water::pills`).
- The tint is the blur look's own, dyed as it is. The blur and its line are there under the bend, not shown: the bend comes over them in 160 ms
  once there are pictures, and they stay for good where Windows makes none or refuses an effect (`Glass::shown`).
- *One that leaves takes its edge and its shadow with it*: the lens lets go of it once nothing is seen of it any more (`Pane::gone`).
- *Nothing is kept while nobody sees it*: with a full-screen app, with the bar away or with a solid dye the pictures of the windows go and nobody
  listens to them. They come back with the glass.

**What is seen**, for each px of a glass, in this order:

1. *Blurred*: 2.4 px (its deviation, at 100 %) on a pill and 6 on a panel, in between while one grows into the other. With more there is nothing left to see bent.
2. *The light held.* Colours a little richer; then black is lifted and white brought down, more on a panel. Past the edge of the monitor there is as if all
   were there, so nothing darkens the foot of the bar.
3. *Bent.* The edge is a quarter of a circle, 16 px wide on a pill and 23 on a panel. The nearer the rim, the further in it looks (15 to 24 px there), so what is
   behind bends, and comes back in a thin line along the rim. There it gets back the light it was held to, and a little more. (It was nearly three times
   as bright until 2.2.0: over anything light the bent picture was burnt to a flat grey band.)
4. *The tint*, whole. White text over a white window has a contrast of 4.5 on a pill and 6 on a panel.
5. *The light on the edge*: a thin line, strongest at the top left and the bottom right.

**What it costs to move.** Five glasses in a row over stripes, on no window, 240 Hz, RX 6600; the one in the middle gets wider and back ("slides": the rest go
with it), or grows into a panel and back. What the desktop's process took, in four turns each (`cargo test -p lumbak-compose --lib what_moving_costs -- --ignored --nocapture`, with the PC quiet):

| | Glass | Liquid | Its rings as a picture (below), left |
|---|---|---|---|
| Frames there are, sliding and growing | 88-94 and 93-100 % | 94-96 and 92-99 % | 71-97 and 46-74 % |
| 95 % of the frames are no further apart than, growing | 8.3 ms | 4.2-8.3 ms | 12.5-16.7 ms |
| Processor, sliding and growing, Mcycles/s | 8,200-8,600 and 9,900-10,300 | 4,500-5,200 and 7,600-8,000 | 9,000-10,100 and 22,900-29,400 |
| Graphics card | 38 % | 17-18 % | 36-55 % |

On a small window of its own, once each: 94 and 97 % of the frames in glass, 98 and all of them in liquid, 96 and 63 with the picture.

In the whole program, measured before that edge (release, three pills of one look; not since): private memory 18.5 MB with glass and 20.7 with liquid, threads 21 and 22, no graphics driver loaded;
processor 1.7 Mcycles/s and 2.4 with nothing changing behind, 1.7 and 2.8 with a window that goes up and down behind.

**What to know before touching it:**

- *What costs is how much the compositor has to go through at each frame*, on one thread, and above all each sprite of an effect whose maps change: 15 of them (five glasses) lose no frame at
  240 Hz, and 60 lose half. Told but still ones cost next to nothing.
- *An effect takes four brushes at most.* One with a map can be used once in it (so the piece is given three times), one without as often as one likes.
- *A nine-grid brush* can be a brush of an effect if it is of something painted; one of a visual surface ignores its corners. A mask or another effect can't be.
- *Its outline goes in steps* where one of the parts, or a cell of the nine, ends right where the corner of the glass begins, or is next to nothing: Windows doesn't smooth all of a rounded cut there. That is
  what the hair more of the corner, the px more of each end and the 2 px (`OUT`) that the edge goes out of its glass are for.
- *How steep the edge is, is in the alpha alone*: on a monitor in HDR Windows changes the colours of what is painted. (Read of, not tried.)
- *The blur's way*: "speed" makes ripples of thin lines, "balanced" doesn't and costs the same, "quality" costs the processor twice as much. No two pictures of it are quite alike: up to 2 levels of 255.
- *What is on no window* has hard edges until its `BorderMode` is said to be soft.
- A property set that nobody holds stops: what the expressions count with is kept in `Bend`.

**What was tried, and left:**

- *Rings* (14, then a hundred visuals a glass with some hundred expressions), told at each frame: 13 ms a frame for a notification that opens, one in three of those a 240 Hz monitor asks for.
- *Those rings as a picture*, seen while the glass is still and faded as it leaves: 4.3 ms, but as the pills are a row, one that changed took the edge off them all, and it came back as they stopped.
- *The levels as sprites one over the other*, each with its effect: half of the frames.
- *A mesh bent at the edge* (`Windows.UI.Composition.Scenes`): the desktop's graphics at 70 % and not 36, and it lights the picture (black comes out grey).
- *Windows' own light on a material* (`SceneLightingEffect`): it lights by a map of normals and bends nothing.
- *A device of ours with a shader* (as until 2.1): the card's driver in the process, some tens of MB and a dozen threads, and a picture to be taken of what is behind.
