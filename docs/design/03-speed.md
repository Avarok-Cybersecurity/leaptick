# Speed

The work is small: a few multiplications turn a date into a number. So the time goes into what surrounds them, and the
gain comes from leaving that out.

## Dates

- **No loop over years or months.** A date becomes a day number with one formula and back with another, in the same time for
  the year 1900 and the year 9999. Both count years from March, so that the leap day is the last day of a year.
- **64-bit numbers where they fit.** A moment between 1700 and 2100 fits an `i64`. Dividing one is several times faster than
  dividing an `i128`, which is a call into a library.

## Scales

- **A leap second is found without a search.** The time is divided into pieces of 128 days, which hold one at most, and a small table
  says which row may apply. One comparison decides.
- **Constant offsets are added once.** From GPS time to Galileo time there is no step through TAI.
- **ET and TDB share one reduction of the angle.** The iteration needs the sine of angles that are very close to each other. The
  angle is reduced once, and every round adds a small step to it.

## Text

- **The common form is read at once.** `2024-02-29T12:30:00.5 UTC` has its digits and separators in known places. They are
  checked there, and anything else goes to the full parser.
- **Digits are written in pairs** from a table into a buffer on the stack. The caller's formatter sees one string.

## Where little is left to gain

Adding a duration, turning an epoch into seconds and finding the week were a few instructions before, and still are. The table
in the README has them, with the smallest gains.
