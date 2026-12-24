# Roadmap

Where lumbak is heading. It's a list of intentions, not promises: there are no dates, and things
move as we learn. What already shipped is in the [changelog](CHANGELOG.md).

Missing something? [Open an issue](https://github.com/Joansitoh/lumbak/issues). Want to build one of
these? Say so in its issue first and read [CONTRIBUTING.md](CONTRIBUTING.md).

| | |
| --- | --- |
| **Planned** | We want it and know how to do it |
| **Exploring** | Promising, but it has to prove itself first |

## Planned

- **Signed releases.** So Windows knows who lumbak comes from and stops warning about it
  ([how](README.md#code-signing)). Waiting for the project's approval.
- **The keyboard in every panel.** Widget panels in the Islands design can't be used with the
  keyboard alone yet.
- **lumbak's own settings in the Start search.** Type "hide the bar" in lumbak's Start menu and go
  straight to that option, next to the Windows settings it already finds.
- **Smoother panels on 4K displays.** The biggest widget panels still take longer to draw than a
  fast 4K display allows.

## Exploring

### Animations drawn by the graphics card (DirectComposition)

Today the processor draws every panel and hands the picture to Windows, once per frame while
something moves. With [DirectComposition](https://learn.microsoft.com/en-us/windows/win32/directcomp/directcomposition-portal)
a panel would be sent once, and Windows would move, fade and blur it on the graphics card.

That should take work off the processor, above all on 4K and 240 Hz displays. But work moved is not
work saved: if the graphics card pays for it in power or memory, it isn't worth it for something
that is always running.

**How we'll find out**

1. A prototype with two panels only, Start and Alt + Tab, beside today's drawing.
2. Measure both on the same PC: at rest, opening and closing, and with every widget live. On a
   dedicated and on an integrated graphics card, at 1080p and 4K.
3. Decide with the numbers. If it doesn't pass, today's drawing stays.

**What it has to pass**

| | Needed |
| --- | --- |
| Processor | Clearly less while something moves, and still 0 % at rest |
| Graphics card | Nothing at rest, and no noticeable use while a panel opens |
| Memory | No more than today, graphics memory included |
| Fluidity | Every frame on time at 240 Hz, and at 4K |
| Look | The same shapes, blur and transparency |
| Where it runs | Windows 10 and 11, without a dedicated graphics card too |
