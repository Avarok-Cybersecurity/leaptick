# 15. Primary sources

Each value used by sections 10 to 14, as printed in the document named. "Same" means hifitime 4.3.3
behaves accordingly. Every document listed was opened; URLs, fetch dates and copies are in `SOURCES-B.md`.
Page numbers are those of the PDF file.

## 15.1 TAI - UTC

**IERS Bulletin C 72**, Paris, 06 July 2026: "NO leap second will be introduced at the end of December
2026." and "from 2017 January 1, 0h UTC, until further notice : UTC-TAI = -37 s". It is the latest
bulletin on 2026-12-31; the next one normally follows in January. **No leap second after 2017-01-01 has been announced.**

**IERS `Leap_Second.dat`** ("Updated through IERS Bulletin 72 issued in July 2026", "File expires on 28 June
2027") and the **IANA `leap-seconds.list`** (expiry line `#@ 4023129600`, 2027-06-28) hold these 28 rows,
in agreement with each other, with the NAIF kernel below and with hifitime:

| TAI-UTC from 0h UTC | s | | s | | s | | s |
|---|---|---|---|---|---|---|---|
| 1972-01-01 | 10 | 1978-01-01 | 17 | 1988-01-01 | 24 | 1997-07-01 | 31 |
| 1972-07-01 | 11 | 1979-01-01 | 18 | 1990-01-01 | 25 | 1999-01-01 | 32 |
| 1973-01-01 | 12 | 1980-01-01 | 19 | 1991-01-01 | 26 | 2006-01-01 | 33 |
| 1974-01-01 | 13 | 1981-07-01 | 20 | 1992-07-01 | 27 | 2009-01-01 | 34 |
| 1975-01-01 | 14 | 1982-07-01 | 21 | 1993-07-01 | 28 | 2012-07-01 | 35 |
| 1976-01-01 | 15 | 1983-07-01 | 22 | 1994-07-01 | 29 | 2015-07-01 | 36 |
| 1977-01-01 | 16 | 1985-07-01 | 23 | 1996-01-01 | 30 | 2017-01-01 | 37 |

**IERS `UTC-TAI.history`**, 1961 to 1971: TAI-UTC was a linear function, for example from 1968 Feb. 1:
"4.213 170 0s + (MJD - 39 126) x 0.002 592s", which is 9.892242 s at the end of 1971.
The constants of hifitime rows 1 to 13 are those of this file (1.422818 to 4.213170) **without the drift term**.
Row 0 (1960-01-01, 1.417818) is not in this file, which starts in 1961; no primary source for it was found.

**ITU-R TF.460-6 (2002)**, Annex 1, 2.1: "A positive or negative leap-second should be the last second of a UTC
month"; 1.2: UTC - UT1 "should not exceed +-0.9 s". 2.2: it "begins at 23h 59m 60s and ends at 0h 0m 0s of the first day of the" next month.

**POSIX** (IEEE Std 1003.1-2024, Issue 8, Base Definitions 4.19): seconds since the Epoch are
`tm_sec + tm_min*60 + tm_hour*3600 + tm_yday*86400 + ...`, each day counted as 86400 s. hifitime's UNIX count: same.

| Difference | Size | Who would notice |
|---|---|---|
| UTC is switched when the TAI count equals the UTC timestamp, not p seconds later (p = TAI-UTC before the change, 10 to 36) | 1 s, for the last p seconds before each leap second | anyone converting TAI, TT or GNSS time to UTC just before midnight of 27 dates (1972-07-01 to 2017-01-01; 1972-01-01 itself is described in 11.3) |
| 23:59:60 is stored as 23:59:59 and never printed | 1 s, label lost | logs and event times inside a leap second |
| 23:59:60 is accepted on 1971-12-31 | no such second existed | validators |
| UTC = TAI before 1972 in conversions | 1.4 to 9.9 s in 1961-1971 | historical satellite and astronomy data |
| `leap_seconds(false)` leaves out the drift term | up to 5.7 s (1971) | the same |

## 15.2 TT - TAI

- **IAU 1991 Resolution A4**, Recommendation IV, 3: at 1977 January 1, 0h 0m 0s TAI exactly, TT has "the reading 1977
  January 1, 0h 0m 32.184 s exactly".
- **IERS Conventions (2010)**, TN 36, chapter 10, p. 151: "TT = TAI + 32.184 s". Same.

## 15.3 TDB and ET

**NAIF `naif0012.tls`** and **SPICE "Time Subsystem" required reading** (revision 2021 SEP 10), equations (1)-(3):
`TDB - TT = K sin(E)`, `E = M + EB sin(M)`, `M = M0 + M1 t`, with `DELTET/DELTA_T_A = 32.184`,
`DELTET/K = 1.657D-3`, `DELTET/EB = 1.671D-2`, `DELTET/M = ( 6.239996D0 1.99096871D-7 )`;
"accurate to about 0.000030 seconds". hifitime `ET`: same formula and constants. `t` is ET past J2000, as in the text.
SPICE treats ET and TDB as one scale; hifitime has two, up to 31.3 us apart in 1900-2100 and 9.3 us in 1972-2030.

**IAU 2006 Resolution B3**: "TDB = TCB - LB x ( JDTCB - T0 ) x 86400 + TDB0, where T0 = 2443144.5003725, and
LB = 1.550519768x10^-8 and TDB0 = -6.55 x 10^-5 s are defining constants"; JDTCB is T0 "for the event 1977 January 1
00h 00m 00s TAI at the geocenter". hifitime: same constants.

**USNO Circular 179** (2005), eq. 2.6, p. 29: TDB = TT + 0.001657 sin(628.3076 T + 6.2401) plus six smaller terms,
T in centuries of TT from J2000. Used here as an independent yardstick for the size of the periodic error.

The short formula of hifitime `TDB` (0.001658, 0.0167, 357.528 deg, 35999.050 deg/century) is printed in the ESA
Navipedia page "Transformations between Time Systems", eq. 19, a secondary source. No primary source for it was opened.

| Difference | Size | Who would notice |
|---|---|---|
| Rate in `TDB`: 1.990910018065731e-7 rad/s, against 35999.050 deg/century = 1.9909687368179608e-7 (relative 2.95e-5) | 9.4 us in 1972-2030, 31 us at 1900 and 2100, growing with distance from 2000 | comparison with a program using the same textbook formula |
| `ET` against USNO eq. 2.6 | up to 32 us (1972-2030), 37 us (1900-2100) | pulsar timing, light-time work at the 10 km level |
| `TDB` against USNO eq. 2.6 | up to 34 us (1972-2030), 62 us (1900-2100) | the same |
| `from_jde_et`, `from_jde_tdb` use a constant 32.184935 s | up to 2.6 ms | ephemeris lookups by ET/TDB Julian date |

## 15.4 TCG, TCB

- **IAU 2000 Resolution B1.9**, p. 26: "dTT/dTCG = 1 - LG, where LG = 6.969290134 x 10^-10 is a defining constant". Same.
- **IERS Conventions (2010)**, eq. 10.1: `TCG - TT = LG / (1 - LG) x (JDTT - T0) x 86400 s`, T0 = 2443144.5003725.
  Same (12.5). Eq. 10.3 repeats IAU 2006 B3.
- **IAU 1991 A4**, Recommendation III, 2: the reading of TCG and TCB is 1977 January 1, 0h 0m 32.184 s exactly at
  1977 January 1, 0h TAI at the geocentre.

hifitime TCG: that reading exactly. hifitime TCB: 32.184013653 s, **13.7 us** too much. Cause: IAU 2006 B3 shifts TDB
by -65.5 us there, while the periodic formula gives -51.8 us. TCB is the exact linear function of hifitime's own `TDB` at
every date checked (1977, 2000, 2026, 2100: within f64 rounding), so the 13.7 us is the error of that formula at one date.
Everyone needing TCB below 60 us needs a full TDB series.

## 15.5 GNSS times

| System | Document | Statement | hifitime |
|---|---|---|---|
| GPS | IS-GPS-200N, 01-AUG-2022, 3.3.4, p. 56 | zero "midnight on the night of January 5, 1980/morning of January 6, 1980", UTC(USNO); week of 604,800 s; no leap seconds | same: TAI - GPST = 19 s |
| Galileo | OS SIS ICD Issue 2.2, November 2025, 5.1.2, p. 72 | "13 seconds before midnight between August 21st and August 22nd, 1999, i.e.: GST was equal to 13 seconds on August 22, 1999 at 00:00:00 UTC" | same: TAI - GST = 19 s |
| BeiDou | BDS-SIS-ICD-B1I-3.0, February 2019, 3.3, p. 7 | "00:00:00 on January 1, 2006 of Coordinated Universal Time" | same: TAI - BDT = 33 s |
| QZSS | IS-QZSS-PNT-006, July 11, 2024, 5.1, p. 130 | "QZSST shall be delayed from TAI by 19 seconds"; week numbers from January 6, 1980 | same |
| NavIC | ISRO-IRNSS-ICD-SPS-1.1, August 2017, 5.7, p. 25 | "00:00 UT on Sunday August 22nd 1999"; "IRNSS time, August 22nd 1999, 00:00:00 corresponds to UTC time August 21st 1999, 23:59:47" | same: TAI - IRNSST = 19 s |

BDS-SIS-ICD-B1C-1.0 (December 2017) was opened too and not quoted. All five systems keep their time within tens of
ns to 1 us of the nominal offset and broadcast the rest; hifitime has the nominal offsets only.

Differences are in the texts, not the numbers: the hifitime page says IRNSST is 19 s *ahead* of TAI (it is behind);
it dates the BDT start "2005 Dec 31st midnight" (the same instant as 2006-01-01 00:00 UTC) and calls BDT
synchronized with UTC (true at the start only; 4 s apart since 2017). `to_time_of_week` is not reduced modulo 1024,
4096 or 8192 as in the broadcast messages. `weekday_in_time_scale` is one day late for GNSS scales (13.5), although
all five zeros are Sundays by these documents.

## 15.6 Lunar scales

**Bourgoin, Defraigne, Meynadier, "Lunar Reference Timescale"**, accepted manuscript, arXiv:2507.21597v2
(6 Jan 2026), doi 10.1088/1681-7575/ae2c03; the paper named on the hifitime page.

- Below eq. 19: T0 is "defined by the IAU [2024] such that the reading of TCL be 1977 January 1st, 0h 0m 32.184s when
  the reading of TCB be 1977 January 1st, 0h 0m 32.184s".
- Eq. 47, p. 28: `TL = TCL + Df (TCL - TCL0) + const0`, three options; (iii): "there are only periodic variations
  between TL and TT". Table 2, p. 30: mean rate of TCL against TT 6.8 x 10^-10, 58.7 us/day.
- The paper discusses options. It is a proposal; no agreed definition of TL was found.

| Difference | Size | Who would notice |
|---|---|---|
| TCL and TL labels read 1977-01-01T00:00:00.184 at the 1977 event, not 00:00:32.184 | 32 s exactly, constant: on 2026-12-31 TL prints 32 s less than TT | anyone printing or parsing TL or TCL dates, or their MJD (but not JD, 13.2) |
| periodic terms left out (documented by hifitime) | amplitude about 127 us by the barycentric formulae of the paper (fig. 2), below 0.5 us in the geocentric form (fig. 4) | lunar timing at that level |
| rate has two digits, as in table 2 | rounding of at most 0.05e-10, 0.43 us per day | the same |

## 15.7 JD and MJD

**IAU 1997 Resolution B1**, p. 7: MJD is "equivalent to the Julian Date minus 2 400 000.5"; a Julian Date begins at
12h and "is composed of 86400 seconds"; "JD be specified as SI seconds in Terrestrial Time"; the scale "should be indicated".
It warns that differences of UTC Julian dates need a leap second correction; hifitime's UTC JD and MJD do as well.

MJD 15020.0 = 1900-01-01T00:00 and JD 2451545.0 = 2000-01-01T12:00: same. Two constants have confusing names:
`JD_J1900` = 2415020.0 is 1899-12-31 **noon**, `JD_J1900_NOON` = 2415020.5 is 1900-01-01 **midnight**.
The MJD constructor error of TL and TCL follows from 15.6.

## 15.8 UT1

**JPL EOP2 files** (`latest_eop2.short`, created 2026-12-31T19:05:58 UTC; header: "MJD (TAI)", "TAI-UT1 (ms)",
"EOP2UT1='UT1'"). Same columns. hifitime does not interpolate between the daily rows: up to 4.4 ms (14.4), 2 m at the equator.

## 15.9 Not opened

IEEE 1588 (PTP; not free: the PTP epoch 1970-01-01T00:00:00 TAI is stated here only as hifitime's behaviour),
IAU 2024 Resolution II (known through the lunar paper only), Fairhead and Bretagnon 1990, the Astronomical Almanac.
