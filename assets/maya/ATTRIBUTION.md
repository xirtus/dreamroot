# Maya day signs: attribution

The twenty day-sign drawings in `day-signs/` are by **CJLL Wright**, from
Wikimedia Commons (the day-sign set shown on Wikipedia's *Maya calendar*
article, files `MAYA-g-log-cal-D01-Imix.png` ... `MAYA-g-log-cal-D20-Ajaw.png`),
licensed under **Creative Commons Attribution 2.5**
(https://creativecommons.org/licenses/by/2.5/).

`day-signs.txt` and `svg/` are vector traces of those drawings, made by
`scripts/maya_glyphs.py` (potrace), and are adaptations of them under the
same licence: credit CJLL Wright when you reuse them. Our changes are the
tracing, the silhouette layer and the seal colours.

These files are under CC BY 2.5, not the GPL-3.0 that covers Dreamroot's code.
`dreamroot-core` embeds `day-signs.txt` (`dreamroot_core::glyphs`), so any
program that draws the signs through it (the Dreamroot app, SexOS) must keep
this credit with it, for example in its About box or licence notes.
