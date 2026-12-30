# The mark

lumbak's mark is a little character: a bar with two eyes and a line under it. The owner made it and its gestures.

- `transparent/`: the white mark with its eyes cut out, for a dark ground. `app/`: the same on its black rounded square.
- Each has `static.svg` (no motion) and twelve gestures (`idle`, `hover`, `click`, `move-left`, `move-right`, `drag`,
  `loading`, `success`, `error`, `notify`, `sleep`, `wake`), animated with CSS inside the SVG.
- `states.json`: each gesture's name, how long a cycle is in ms, and whether it loops.

The program's icon is drawn from `app/static.svg` by `scripts/icon.ps1`. The welcome tour makes the gestures with the
compositor, reading them from `transparent/` (`wake`, `notify`, `click`, `success` and `idle` go inside the program): a change to
one of those files is seen there after a build. The shapes themselves are in `crates/compose/src/moves/puppet.rs`.
