# The Hundredth Lamb

A small game you play as embroidery. A shepherd counts ninety and nine, and goes
looking for the one that is not there — through a wolf-winter, across a sea girdled
by a serpent, ahead of the wolf that swallows the sun, to the tree at the middle of
the world.

It is drawn the way the old hangings were: a long linen strip read left to right,
stem-stitched outlines, laid-and-couched fills, French-knot sheep, borders full of
beasts, and captions sewn into the cloth. The stories are mostly Christian (the lost
sheep, the wolf that shall dwell with the lamb) with Norse ones worked through them
(Fimbulwinter, Jörmungandr, Fenrir, the world tree), as on the Gosforth Cross.

## Play

Open `index.html` in any modern browser. Nothing to install, nothing is loaded
from the network.

| | Keyboard | Touch |
|---|---|---|
| Walk | ← → or A D | ← → |
| Leap | Space, ↑ or W | ↑ |
| Go under the cloth | hold ↓, S or Shift | hold ↓ |

There are no menus. The cloth stitches itself as you walk; the three flames sewn
top-left are your lantern, the tally top-right is the wool you have gathered, and a
ringed cross is a waymark you return to if your thread runs out.

## Build

The page is assembled from `src/` by a tiny script:

```
node build.mjs
```

Every mark on screen is generated in code as individual stitches (`src/stitch.js`),
and the music is synthesised with Web Audio (`src/audio.js`); there are no image or
sound files.
