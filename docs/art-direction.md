# Art direction

## Idea

**Night light.** Your ghost is a mouse pointer that stayed up past yesterday: a small, glowing, slightly surprised sheet ghost whose sharp top is the exact spot it points at. Everything sits on deep night blue, the ghost gives off soft coloured light, and one warm colour, candle gold, means "here, now".

## Palette

| Name | Value | Used for |
| --- | --- | --- |
| Night | `#0E1024` | Banner, message pill, trail picture |
| Ink | `#161A3A` | Outlines, eyes, ring faces, numbers on gold |
| Candle gold | `#FFC53D` | The next ring, clicks in the trail picture, your best run |
| Frost | `#B0D6FF` | The first look, ring rims, the app's own colour |
| Mint | `#99F2C7` | Look |
| Peach | `#FFBD94` | Look |
| Grape | `#CFB0FF` | Look |
| Asleep | `#B8BAC7` | Recording off |
| Blush | `#FF7D99` | Cheeks only |

The trail picture runs through the day: `#5AA6FF`, `#9D7AFF`, `#FF739E`, `#FFAD52`.

## Shapes

- **Ghost.** 38 x 48 at 100%. A pointed head like a pointer, leaning the way a pointer leans, three tails that grow longer towards one side, a thick ink outline. Two tall eyes with a white spark, a small round mouth, pink cheeks, one highlight. Asleep: closed curved eyes, no mouth, no cheeks, no glow.
- **It is not the real cursor.** It is see-through, tinted, more so towards the tails, and it glows. A real cursor is solid black and white with hard edges.
- **Trail.** Round dots that shrink as they get older.
- **Ripple.** A ring in the ghost's colour between two ink lines, so it shows on white and on black.
- **Next ring.** Solid gold, ink number, larger than the rest, white keyline and a halo.
- **Later rings.** Ink face, white number, frost rim, fading with distance from now.
- **Message pill.** Night, thin frost rim, a small ghost on the left.

## Motion

- The ghost glides and fades. It never bounces or wobbles.
- A click makes one ring that grows in three steps and fades.
- The next ring's halo breathes once every 0.9 seconds. Nothing else pulses.
- Only position and see-through change from frame to frame.

## Type

- App: Segoe UI Semibold, white on night.
- README art: Fredoka, semibold for the name, medium for the tagline.

## Do

- Keep the tip of the head on the exact pointer position.
- Check every change on white, on black and on a busy picture at real size.
- Give anything that can sit on any desktop both a dark edge and a light or coloured body.
- Show the real app on the made-up desktop with made-up recordings.

## Don't

- Don't use gold for decoration. It means "go here".
- Don't give the ghost a plain white solid body or lose the glow and the fade.
- Don't add text, sparkles or moving parts that pull the eye while someone is working.
- Don't draw a new picture every frame.
