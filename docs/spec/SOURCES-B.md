# Sources and experiments for sections 10 to 15

Author B. Target: hifitime 4.3.3, run as a black box. All fetches on 2026-12-31 (local time).

## Read: the crate's public pages

`https://docs.rs/hifitime/4.3.3/hifitime/` and below it: crate index (which includes the README), list of all items, `struct.Epoch`,
`struct.Duration`, `enum.TimeScale`, `enum.Weekday`, `struct.Polynomial`, module `leap_seconds` with its four items,
module `ut1` with its two items, the three error enums, and the pages of the public constants.

## Read: standards, data and papers

| Document | URL |
|---|---|
| IERS Bulletin C 72, 06 July 2026 | https://datacenter.iers.org/data/latestVersion/bulletinC.txt, also https://hpiers.obspm.fr/iers/bul/bulc/bulletinc.dat |
| IERS Leap_Second.dat | https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat |
| IERS leap-seconds.list | https://hpiers.obspm.fr/iers/bul/bulc/ntp/leap-seconds.list |
| IERS UTC-TAI.history | https://hpiers.obspm.fr/eoppc/bul/bulc/UTC-TAI.history |
| IANA leap-seconds.list, expires 2027-06-28 | https://data.iana.org/time-zones/data/leap-seconds.list |
| NAIF naif0012.tls (newest in its directory) | https://naif.jpl.nasa.gov/pub/naif/generic_kernels/lsk/naif0012.tls |
| SPICE Time Subsystem required reading, 2021 SEP 10 | https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/time.html |
| IS-GPS-200N, 01-AUG-2022 | https://www.gps.gov/sites/default/files/2025-07/IS-GPS-200N.pdf |
| Galileo OS SIS ICD 2.2, November 2025 | https://www.gsc-europa.eu/sites/default/files/sites/all/files/Galileo_OS_SIS_ICD_v2.2.pdf |
| BDS-SIS-ICD-B1I-3.0, February 2019 | http://www.beidou.gov.cn/xt/gfxz/201902/P020190227593621142475.pdf |
| BDS-SIS-ICD-B1C-1.0, December 2017 | http://www.beidou.gov.cn/xt/gfxz/201712/P020171226741342013031.pdf |
| IS-QZSS-PNT-006, July 11, 2024 | https://qzss.go.jp/en/technical/download/pdf/ps-is-qzss/is-qzss-pnt-006.pdf |
| ISRO-IRNSS-ICD-SPS-1.1, August 2017 | https://www.isro.gov.in/media_isro/pdf/SateliteNavigation/irnss_sps_icd_version1.1-2017.pdf |
| IAU 1991 Res. A4 | https://www.iau.org/static/resolutions/IAU1991_French.pdf (archived copy) |
| IAU 1997 Res. B1 | https://www.iau.org/static/resolutions/IAU1997_French.pdf (archived copy) |
| IAU 2000 Res. B1.9 | https://www.iau.org/static/resolutions/IAU2000_French.pdf (archived copy) |
| IAU 2006 Res. B3 | https://www.iau.org/static/resolutions/IAU2006_Resol3.pdf (archived copy) |
| IERS Conventions (2010), TN 36, chapter 10 | https://www.iers.org/SharedDocs/Publikationen/EN/IERS/Publications/tn/TechnNote36/tn36_151.pdf (archived copy) |
| ITU-R TF.460-6 (2002) | https://www.itu.int/dms_pubrec/itu-r/rec/tf/R-REC-TF.460-6-200202-I!!PDF-E.pdf |
| POSIX, IEEE Std 1003.1-2024, 4.19 | https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap04.html |
| USNO Circular 179 | https://arxiv.org/pdf/astro-ph/0602086 |
| Lunar Reference Timescale, v2, 6 Jan 2026 | https://arxiv.org/pdf/2507.21597v2 |
| Navipedia, Transformations between Time Systems | https://gssc.esa.int/navipedia/index.php?title=Transformations_between_Time_Systems |
| JPL EOP2, short and long series | https://eop2-external.jpl.nasa.gov/eop2/latest_eop2.short, `.long` |

"Archived copy": the address itself answered 404 (IAU, IERS Conventions PDF), so the capture at web.archive.org was read.
The IAU scans of 1991 and 1997 have a poor text layer; the quotes correct obvious character errors (`O` for `0`).
Also fetched and not used: Galileo OS SIS ICD 2.1, IS-QZSS-PNT-005, RINEX 4.02, arXiv astro-ph/0303376.

## Not opened

- Any `.rs` file of hifitime, its repository, the docs.rs source view, or the source of another time library.
- IEEE 1588, IAU 2024 Resolution II, Fairhead and Bretagnon 1990, the Astronomical Almanac.
- `https://iers-conventions.obspm.fr` did not answer.
- The network functions `is_up_to_date`, `from_url`, `from_iana`, `download_from_jpl`, `download_short_from_jpl` were not run.

## Experiments

Small programs linked hifitime as a dependency, evaluated models written from behaviour, and counted
mismatches on random inputs, limits and chosen edges. aarch64 macOS, release build, `std`; the relativistic models also
with `no_std`. Counts are in each section. The two that mattered most:

- Switch points (12.8): bisecting for the exact ns where an output steps. It found a wrong order of operations
  that 25,000,000 random instants had passed with one failure.
- Scanning neighbouring f64 values of a constant to isolate `G1` (12.1).

The golden cases in `cases/` were written by the same programs from hifitime's output, not from the models:
`scale-pairs`, `scale-compare`, `leap-boundaries`, `relativistic`, `relativistic-steps`, `count-constructors`,
`count-getters`, `weeks`, `polynomial`, `ut1`. Each has its own header; they do not follow the `op, arg, expected` layout of
`cases/README.md`. Counts are total nanoseconds, f64 values are bits in hex.

## Incidents

- No source line of hifitime was seen. Compiler output was limited to one-line messages.
- The crate page has a section on adding a time scale that names some internal files and functions, and doc comments
  describe the TDB conversion as iterative. Nothing was taken from the names; the iteration counts in section 12 were found by experiment.
- The author had a vague memory of a TDB rate constant near 1.99096871e-7 from general reading. The value in 12.1 is the
  one isolated by experiment.
- Panic texts seen: `Attempted to create a Duration from a non-finite number`,
  `index out of bounds: the len is 42 but the index is 42`.
