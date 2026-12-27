# Breaker addendum 5: letters give

December 27, 2026. The owner's word: "Yes, start", to "Shall I teach the new line breaker to
adjust the spacing between letters?" This is step L1. It ends decision 60's "letters give
nothing" and keeps decisions 55 and 59: letter give is carried on the boxes, and its limit is
firm. The readings are the lead's.

39. **What a box carries.** `letters.widen` and `letters.narrow` are each nought to 2^37 units,
    or `piece_range`. The give lies after the box, between it and the next one. It counts on a
    line only when another box follows on that line, and both stand after the line's last tab. So
    the last box on a line, whose give would open a gap at the edge, gives nothing. A box narrows
    by at most its own width.
40. **Letters only help spaces.** On a line whose finite stretch, the standing give's included,
    is nought, letters widen by nought. On one whose shrink is nought, they narrow by nought. So
    a word alone on its line is not spaced out to the edge, and the ruling on lone words stands.
    The try's added give does not count here. Letters share only the finite order of stretch: on
    a line with stretch of an infinite order they are given no share of the room.
41. **The strain.** With a shortfall D above nought, finite stretch S, added give A and letters'
    widening L: when D is at most S + A + L the strain is D over S + A + L. Past that the letters
    are at their limit and the spaces take the rest, so the strain is D - L over S + A. The two
    agree where they meet, at one. Below nought the give is the shrink and the letters' narrowing
    together, and a line that needs more cannot be set. Which lines Exact can set, their class
    and their score are all read from this one strain. Where S + A is nought and L is not, which
    the walk never gives, a D past L is a line with no give.
42. **The places.** While D is at most S + L, spaces and letters share it in proportion to their
    give, in one sharing, rounded as before. Past that each letter gap takes its whole give,
    which is exact, and the spaces share what is left. A place's `natural` then holds the
    letters' whole give as well as the natural lengths, and its `shared` the spaces' share.
    Below nought they share in proportion. A line set at its natural width is unchanged.
43. **The proved stop** takes the narrowing of every box since the last tab, the last one's
    included and whatever the shrink, since a later piece can bring it all into play. A word's
    least width (readings 34 to 38) takes it by readings 39 and 40, so it
    can be less in a slot whose standing give shrinks than in one of the same room whose does not. The check of the declared
    range adds the letters' widening to the finite stretch, and their narrowing to the shrink.

44. **The extra give is a fiftieth** of the narrowest line's width, not the twentieth addendum 4
    advised. It is advice to the caller; no rule changes. On 400 paragraphs of real type at each
    width, the lines that were a lone word or had spaces over three times their usual width,
    and after the stroke those alone or over five times it:

    | Extra give | 8 ems | 12 ems | 16 ems |
    |---|---|---|---|
    | A twentieth | 3,879 / 2,220 | 1,311 / 409 | 372 / 69 |
    | A thirty-third | 3,391 / 2,044 | 1,146 / 337 | 353 / 62 |
    | A fiftieth | 3,170 / 2,080 | 992 / 341 | 323 / 67 |
    | A hundredth | 3,022 / 2,211 | 831 / 433 | 241 / 116 |
    | Today's engine | 3,601 / 2,626 | 872 / 427 | 266 / 107 |

    A fiftieth keeps nearly all the saving in the worst lines and loosens fewer others. Where
    narrow lines open into a wide one it left no more lines over a fifth empty than a twentieth
    did, in each of four texts and 180 shapes, by estimated letter widths.

`LineFacts.letters` is what counts on that line by readings 39 and 40. Stretch of an infinite
order does not change it; only the places are kept from the letters. With every letter give at
nought nothing changes.

The host gives each letter gap a widening of 1/80 and a narrowing of 1/125 of the type size, the
limits today's engine has, and gives none to text that is not justified.
