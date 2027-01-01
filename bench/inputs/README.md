# Inputs of the `real-*` workloads

Only the date and time columns of public files, fetched on 2026-12-31. 4,096 lines each.

| File | From | Lines |
|---|---|---|
| `iss-ephemeris.txt` | NASA, orbit ephemeris message of the International Space Station, 8 January 2024, [`ISS.OEM_J2K_EPH.txt`](https://nasa-public-data.s3.amazonaws.com/iss-coords/2024-01-08/ISS_OEM/ISS.OEM_J2K_EPH.txt) | the first 4,096 states |
| `navigation.txt` | International GNSS Service, merged broadcast navigation messages of 14 February 2024, [`BRDC00IGS_R_20240450000_01D_MN.rnx`](https://igs.bkg.bund.de/root_ftp/IGS/BRDC/2024/045/BRDC00IGS_R_20240450000_01D_MN.rnx.gz) | every sixth record: satellite and time of clock |
| `clocks.txt` | International GNSS Service, final clock solution of 4 February 2024, [`IGS0OPSFIN_20240350000_01D_30S_CLK.CLK`](https://igs.bkg.bund.de/root_ftp/IGS/products/2300/IGS0OPSFIN_20240350000_01D_30S_CLK.CLK.gz) | every thirtieth record: name and epoch |

The data of the International GNSS Service are openly available without restriction; the service asks
to be cited: Johnston, G., Riddell, A., Hausler, G. (2017), The International GNSS Service, in Springer
Handbook of Global Navigation Satellite Systems, doi 10.1007/978-3-319-42928-1. None of the providers
endorses this project.
