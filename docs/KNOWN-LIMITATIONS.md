# Known limitations

Problems that can happen, but that we leave on purpose, and why.

- `fetch` skips a picture at one of GitHub's older addresses, and doesn't say so, if the address is in an ordinary link or stands alone. On 30 December 2026, no open issue of BlueWallet had such a picture. The only four were in two closed issues from 2019.
- If a report has a stray `![`, `fetch` leaves out the pictures between it and the next `](`, and doesn't say so. On 30 December 2026, this was in none of BlueWallet's issues.
- `fetch` builds the search pattern for GitHub's older addresses again for each address that isn't at the new one. It costs a little time and does no harm.
- `fetch` also says `SAVED` if curl is missing. We install curl wherever we run it.
- If a link's address has a picture's address inside it, `fetch` replaces that part too. If `.png` follows a picture's address, the file name in `report.md` ends in `.png.png`. On 30 December 2026, neither was in any of BlueWallet's issues.
- `fetch` accepts a file with only the start of a picture, if it was uploaded like that. It is rare, and we can't do anything about it.
- If a file is over the size limit, curl prints a write error before `fetch` gives the right reason. The right reason still comes last.
