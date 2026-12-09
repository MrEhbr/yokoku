# Changelog

All notable changes to this project will be documented in this file. See [conventional commits](https://www.conventionalcommits.org/) for commit guidelines.

---
## [0.14.0](https://github.com/MrEhbr/yokoku/compare/v0.13.0..v0.14.0) - 2026-12-09

### Features

- **(notifications)** send Telegram notifications to a group topic - ([59e3135](https://github.com/MrEhbr/yokoku/commit/59e3135d0e93b565b9785d37d4e43fe537228bdc)) `+43 / -2 across 7 file(s)` - Aleksei Burmistrov
- **(notifications)** show the new chat id when a Telegram group became a supergroup - ([31062e7](https://github.com/MrEhbr/yokoku/commit/31062e798314f09887f3ce56a5fce8062553bcd9)) `+20 / -0 across 2 file(s)` - Aleksei Burmistrov

### Statistics

- 2 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 2 commit(s) parsed as conventional.
- Diff totals: +63 / -2 across 9 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 5 day(s) since the previous release.

## [0.13.0](https://github.com/MrEhbr/yokoku/compare/v0.12.0..v0.13.0) - 2026-12-04

### Bug Fixes

- **(downloads)** track a torrent added again after it left the client - ([edad4cc](https://github.com/MrEhbr/yokoku/commit/edad4cc740885f83e5a292d28354014115c46ad5)) `+206 / -95 across 14 file(s)` - Aleksei Burmistrov

### Features

- **(notifications)** send rich notifications to Telegram and ntfy - ([ced4259](https://github.com/MrEhbr/yokoku/commit/ced425955bc848a73837f13c6f65e3dfdbf83cf9)) `+1198 / -179 across 24 file(s)` - Aleksei Burmistrov
- **(rich-notifications/01-01)** build notifications from library data - ([8d03940](https://github.com/MrEhbr/yokoku/commit/8d03940d98ed5d5a87a18d5fcbff0c813395a11f)) `+700 / -231 across 23 file(s)` - Aleksei Burmistrov

### Miscellaneous Chores

- **(deps)** update url and cookie for advisories - ([7d33c7d](https://github.com/MrEhbr/yokoku/commit/7d33c7d7a22a263133b1fcb636faab45f3360693)) `+7 / -6 across 2 file(s)` - Aleksei Burmistrov

### Statistics

- 4 commit(s) contributed to the release.
- 14 day(s) between first and last commit.
- 4 commit(s) parsed as conventional.
- Diff totals: +2111 / -511 across 63 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 23 day(s) since the previous release.

## [0.12.0](https://github.com/MrEhbr/yokoku/compare/v0.11.0..v0.12.0) - 2026-11-11

### Features

- **(notifications)** add Telegram as an alternative notification service - ([05d251d](https://github.com/MrEhbr/yokoku/commit/05d251df56d98893e330dc97de09311f87a0039a)) `+454 / -23 across 18 file(s)` - Aleksei Burmistrov

### Miscellaneous Chores

- **(deps)** ignore RUSTSEC-2026-0459 until sqlx supports libsqlite3-sys 0.39 - ([5f75e2a](https://github.com/MrEhbr/yokoku/commit/5f75e2a02842baa70788c09eff8b21a9aa651ec3)) `+3 / -1 across 1 file(s)` - Aleksei Burmistrov

### Build

- **(deps)** bump crate-ci/typos (#14) - ([d3abc40](https://github.com/MrEhbr/yokoku/commit/d3abc4049cb0e2d4bdcd12da9186ee865e5e251d)) `+1 / -1 across 1 file(s)` - dependabot[bot]
- **(deps)** bump rstest from 0.27.0 to 0.28.0 (#12) - ([5008915](https://github.com/MrEhbr/yokoku/commit/50089152c1d19821e53c98773e3cbb95456a6dd8)) `+5 / -5 across 2 file(s)` - dependabot[bot]
- **(deps)** bump the patch-and-minor group across 1 directory with 4 updates (#15) - ([206579b](https://github.com/MrEhbr/yokoku/commit/206579b3c83c9116c5f923c93ca841e683ca985c)) `+15 / -48 across 1 file(s)` - dependabot[bot]

### Statistics

- 5 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 5 commit(s) parsed as conventional.
- Diff totals: +478 / -78 across 23 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 18 day(s) since the previous release.

## [0.11.0](https://github.com/MrEhbr/yokoku/compare/v0.10.0..v0.11.0) - 2026-10-24

### Bug Fixes

- **(deps)** update rustls-webpki and webpki roots for RUSTSEC-2026-0381/0382/0383 - ([e356f21](https://github.com/MrEhbr/yokoku/commit/e356f215779902a6774251305dc0b8b9c176c505)) `+6 / -6 across 1 file(s)` - Aleksei Burmistrov
- **(deps)** update yanked yoke-derive to 0.8.4 - ([1a95754](https://github.com/MrEhbr/yokoku/commit/1a9575406d5c1f13915d6ed465f427017c5f7499)) `+2 / -2 across 1 file(s)` - Aleksei Burmistrov

### Features

- **(notifications)** add ntfy and a test notification in Settings - ([6bf8108](https://github.com/MrEhbr/yokoku/commit/6bf810883056f55b64e4293175fb7b04e9d6872d)) `+354 / -9 across 19 file(s)` - Aleksei Burmistrov
- **(notifications)** notify about imports, reviews, failures and torrents - ([66bc5db](https://github.com/MrEhbr/yokoku/commit/66bc5db5928964154e353be294eaab079202ff02)) `+741 / -27 across 19 file(s)` - Aleksei Burmistrov
- **(web)** split Settings into pages with a sidebar - ([7c72f78](https://github.com/MrEhbr/yokoku/commit/7c72f78b533309d0820ef085429d28c4bb035a5b)) `+201 / -167 across 9 file(s)` - Aleksei Burmistrov

### Refactoring

- replace Handler&lt;E> and Subscription with a Subscriber trait - ([bca60b8](https://github.com/MrEhbr/yokoku/commit/bca60b83b3dc81b4f239880e71edd6bd172b9c15)) `+459 / -626 across 35 file(s)` - Aleksei Burmistrov
- add a Job trait and run each job's logic in its own run - ([abb8ec8](https://github.com/MrEhbr/yokoku/commit/abb8ec87b7d08a4d4a7776b58e047df413fd5570)) `+674 / -519 across 29 file(s)` - Aleksei Burmistrov
- move subscribers, jobs and event plumbing from App into Background - ([a08346b](https://github.com/MrEhbr/yokoku/commit/a08346b8ee3c3710f265fdf9b0fdc3e3f9adc2b1)) `+168 / -169 across 9 file(s)` - Aleksei Burmistrov
- share the use cases between App and the web AppState as Services - ([ad99495](https://github.com/MrEhbr/yokoku/commit/ad99495ffea0b4f8668c223779103f8e89417a3e)) `+83 / -81 across 6 file(s)` - Aleksei Burmistrov
- tidy the serve entry point and its web state - ([43f7e5b](https://github.com/MrEhbr/yokoku/commit/43f7e5b42e45b3969326f49168dc84e48841f956)) `+97 / -87 across 10 file(s)` - Aleksei Burmistrov

### Tests

- **(service)** wait for the service's own start before sending requests - ([98af4e7](https://github.com/MrEhbr/yokoku/commit/98af4e777e4bfc394377c4fd0a7e21b452dbb959)) `+31 / -22 across 1 file(s)` - Aleksei Burmistrov

### Build

- **(deps)** bump crate-ci/typos (#8) - ([56e797f](https://github.com/MrEhbr/yokoku/commit/56e797fd2f7d1cae72d17c961bbf2c5797435979)) `+1 / -1 across 1 file(s)` - dependabot[bot]
- **(deps)** bump the patch-and-minor group across 1 directory with 10 updates (#11) - ([1d1a154](https://github.com/MrEhbr/yokoku/commit/1d1a154e1cb67c630b7ba087529e9e1124e024cb)) `+78 / -33 across 1 file(s)` - dependabot[bot]

### Statistics

- 13 commit(s) contributed to the release.
- 1 day(s) between first and last commit.
- 13 commit(s) parsed as conventional.
- Diff totals: +2895 / -1749 across 141 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 13 day(s) since the previous release.

## [0.10.0](https://github.com/MrEhbr/yokoku/compare/v0.9.0..v0.10.0) - 2026-10-11

### Features

- **(web)** show the series folder as a labelled row with whether it exists - ([e60fccf](https://github.com/MrEhbr/yokoku/commit/e60fccf2dc84f6d8ccef2b0c0320bd0da41579a1)) `+44 / -11 across 5 file(s)` - Aleksei Burmistrov

### Statistics

- 1 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 1 commit(s) parsed as conventional.
- Diff totals: +44 / -11 across 5 file change(s) (sum across commits, may double-count files touched in multiple commits).

## [0.9.0](https://github.com/MrEhbr/yokoku/compare/v0.8.0..v0.9.0) - 2026-10-11

### Bug Fixes

- **(imports)** never mark a download imported by an import that placed nothing - ([3c536cb](https://github.com/MrEhbr/yokoku/commit/3c536cba497f001cf94d90020cd8644c8df3ca1e)) `+45 / -6 across 6 file(s)` - Aleksei Burmistrov
- **(imports)** wait for the download client to finish moving files before planning - ([a485f9b](https://github.com/MrEhbr/yokoku/commit/a485f9b80b5b93a5d81cde2c8a45b3132a4c3654)) `+42 / -7 across 4 file(s)` - Aleksei Burmistrov

### Features

- **(web)** scan the item's folder on refresh - ([8520bbc](https://github.com/MrEhbr/yokoku/commit/8520bbca0cfecbdd2e130b7994ea5db7852fb293)) `+20 / -7 across 3 file(s)` - Aleksei Burmistrov
- **(web)** show the series folder on its page - ([0c06048](https://github.com/MrEhbr/yokoku/commit/0c0604857364a0aa4a3e988ed71855cc4aa8c4b5)) `+17 / -4 across 3 file(s)` - Aleksei Burmistrov

### Statistics

- 4 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 4 commit(s) parsed as conventional.
- Diff totals: +124 / -24 across 16 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 4 day(s) since the previous release.

## [0.8.0](https://github.com/MrEhbr/yokoku/compare/v0.7.0..v0.8.0) - 2026-10-07

### Features

- **(web)** show ratings as coloured chips under the title - ([48cf841](https://github.com/MrEhbr/yokoku/commit/48cf841f260efca8778550e79c8b668b645be544)) `+122 / -60 across 8 file(s)` - Aleksei Burmistrov
- show IMDb ratings on series and movie pages - ([6c8d881](https://github.com/MrEhbr/yokoku/commit/6c8d88126a7b80540739513bed590e47aa3d3c1d)) `+1257 / -86 across 67 file(s)` - Aleksei Burmistrov
- add a completions command and install completions in the Nix package - ([1234eb8](https://github.com/MrEhbr/yokoku/commit/1234eb8994a4238a1f9fdb3ee6a5205ad2c4720d)) `+70 / -1 across 11 file(s)` - Aleksei Burmistrov

### Miscellaneous Chores

- **(infra)** rebuild when a migration changes - ([a170e38](https://github.com/MrEhbr/yokoku/commit/a170e3889665140d6a4af3b3f8d110a008bee6df)) `+3 / -0 across 1 file(s)` - Aleksei Burmistrov

### Refactoring

- derive the job list and names from clap - ([78f1d6d](https://github.com/MrEhbr/yokoku/commit/78f1d6df01c852efcee968b7e29891f098273a29)) `+7 / -34 across 1 file(s)` - Aleksei Burmistrov

### Statistics

- 5 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 5 commit(s) parsed as conventional.
- Diff totals: +1459 / -181 across 88 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 2 day(s) since the previous release.

## [0.7.0](https://github.com/MrEhbr/yokoku/compare/v0.6.1..v0.7.0) - 2026-10-05

### Features

- **(web)** move episode numbering into a dialog - ([38af97b](https://github.com/MrEhbr/yokoku/commit/38af97b43393b7301b34125f4fcd03badb5dddea)) `+157 / -91 across 7 file(s)` - Aleksei Burmistrov
- search releases through Jackett - ([aac4ffc](https://github.com/MrEhbr/yokoku/commit/aac4ffc48e902beffbf56d9efa2fbc51eba202c3)) `+1731 / -41 across 41 file(s)` - Aleksei Burmistrov
- choose trackers to search - ([e51c7f4](https://github.com/MrEhbr/yokoku/commit/e51c7f4eb961abf847ddd761e51b005ad45c3581)) `+746 / -172 across 24 file(s)` - Aleksei Burmistrov

### Miscellaneous Chores

- **(nix)** add Jackett to the dev services - ([f3ab246](https://github.com/MrEhbr/yokoku/commit/f3ab246d4a88bb78a20a7e5215b8182b04bffda8)) `+42 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(web)** serve the gallery on port 9090 - ([02d2b28](https://github.com/MrEhbr/yokoku/commit/02d2b28599a41dec81f08e65511a9703dac9d66b)) `+1 / -1 across 1 file(s)` - Aleksei Burmistrov

### Refactoring

- **(web)** share the add-torrent error messages - ([79ba903](https://github.com/MrEhbr/yokoku/commit/79ba9035614902779478b7d2295dfaaefabf7d28)) `+7 / -2 across 1 file(s)` - Aleksei Burmistrov

### Statistics

- 6 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 6 commit(s) parsed as conventional.
- Diff totals: +2684 / -308 across 75 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 1 day(s) since the previous release.

## [0.6.1](https://github.com/MrEhbr/yokoku/compare/v0.6.0..v0.6.1) - 2026-10-04

### Bug Fixes

- **(web)** keep switches their size on touch screens - ([f20289a](https://github.com/MrEhbr/yokoku/commit/f20289ae6363407fc1e90eea413b1dc26ecade2f)) `+1 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(web)** fit tables and pages on phone screens - ([457b2e1](https://github.com/MrEhbr/yokoku/commit/457b2e1a639af1148b77aeeeb3dd9d80426e7ac3)) `+148 / -66 across 9 file(s)` - Aleksei Burmistrov

### Documentation

- add CLAUDE.md - ([6aaa430](https://github.com/MrEhbr/yokoku/commit/6aaa4306533baf41aaf1b4aee2eecbd5b5b196da)) `+89 / -0 across 1 file(s)` - Aleksei Burmistrov

### Style

- **(web)** apply dx fmt - ([90f3b6a](https://github.com/MrEhbr/yokoku/commit/90f3b6a0c0b4238b9017a5b8ad6955820f99906b)) `+36 / -13 across 6 file(s)` - Aleksei Burmistrov

### Statistics

- 4 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 4 commit(s) parsed as conventional.
- Diff totals: +274 / -80 across 17 file change(s) (sum across commits, may double-count files touched in multiple commits).

## [0.6.0](https://github.com/MrEhbr/yokoku/compare/v0.5.0..v0.6.0) - 2026-10-04

### Bug Fixes

- **(web)** end the live queue stream when the service stops - ([697785e](https://github.com/MrEhbr/yokoku/commit/697785e93140e8d3e20fce14e557d571f0b65be4)) `+53 / -11 across 7 file(s)` - Aleksei Burmistrov

### Features

- **(import)** merge external audio and subtitles into the video - ([bc17d07](https://github.com/MrEhbr/yokoku/commit/bc17d07b38e1c0cfe3e2be61f17c34e6ae3dcb6e)) `+642 / -74 across 23 file(s)` - Aleksei Burmistrov
- show free disk space - ([9991666](https://github.com/MrEhbr/yokoku/commit/99916663586f6b87ab38efc90e24cacd34f1018e)) `+281 / -21 across 26 file(s)` - Aleksei Burmistrov

### Statistics

- 3 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 3 commit(s) parsed as conventional.
- Diff totals: +976 / -106 across 56 file change(s) (sum across commits, may double-count files touched in multiple commits).

## [0.5.0](https://github.com/MrEhbr/yokoku/compare/v0.4.0..v0.5.0) - 2026-10-04

### Features

- **(history)** show where each imported file came from - ([4ac0fab](https://github.com/MrEhbr/yokoku/commit/4ac0fab83b5e0a71ce46bd8b9ff7f1bfbac80726)) `+123 / -26 across 10 file(s)` - Aleksei Burmistrov

### Statistics

- 1 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 1 commit(s) parsed as conventional.
- Diff totals: +123 / -26 across 10 file change(s) (sum across commits, may double-count files touched in multiple commits).

## [0.4.0](https://github.com/MrEhbr/yokoku/compare/v0.3.0..v0.4.0) - 2026-10-04

### Documentation

- use placeholder titles in examples - ([3fccb4a](https://github.com/MrEhbr/yokoku/commit/3fccb4a7c252035a3814b3d52db59eae0392b185)) `+10 / -10 across 6 file(s)` - Aleksei Burmistrov

### Features

- **(cli)** run any scheduled job once with yokoku job - ([34bb48c](https://github.com/MrEhbr/yokoku/commit/34bb48c9818f4d537d451c40f080010efeec770a)) `+86 / -5 across 9 file(s)` - Aleksei Burmistrov
- **(import)** import external audio and name sidecars after their folders - ([787d9f5](https://github.com/MrEhbr/yokoku/commit/787d9f5ea5601d0351a349e71dc98877f0b49573)) `+330 / -175 across 24 file(s)` - Aleksei Burmistrov
- **(web)** show the title on item pages with a copy button - ([67c2a12](https://github.com/MrEhbr/yokoku/commit/67c2a12a10dcb4a706ce346d9240a5975235662d)) `+71 / -12 across 5 file(s)` - Aleksei Burmistrov

### Refactoring

- **(web)** toggle the theme with web-sys - ([7f247e2](https://github.com/MrEhbr/yokoku/commit/7f247e2f57f25745fa098f6963c76705e63e0eee)) `+57 / -36 across 5 file(s)` - Aleksei Burmistrov
- **(web)** detect mobile width with a media query - ([1da0c6c](https://github.com/MrEhbr/yokoku/commit/1da0c6ccce278f7223b3b4c7d8020155ef14c285)) `+46 / -44 across 3 file(s)` - Aleksei Burmistrov

### Statistics

- 6 commit(s) contributed to the release.
- 1 day(s) between first and last commit.
- 6 commit(s) parsed as conventional.
- Diff totals: +600 / -282 across 52 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 1 day(s) since the previous release.

## [0.3.0](https://github.com/MrEhbr/yokoku/compare/v0.2.1..v0.3.0) - 2026-10-03

### Bug Fixes

- **(jobs)** run schedules in the configured time zone - ([e344be6](https://github.com/MrEhbr/yokoku/commit/e344be658e1f39a3b23c792bd4961a39f9d2e046)) `+29 / -8 across 3 file(s)` - Aleksei Burmistrov
- **(release)** escape &lt; in changelog commit messages - ([1b1da01](https://github.com/MrEhbr/yokoku/commit/1b1da01f8a9c818187142e60af8f65d8c93fb255)) `+3 / -5 across 2 file(s)` - Aleksei Burmistrov

### Documentation

- shorten the README - ([8adbc98](https://github.com/MrEhbr/yokoku/commit/8adbc988a1970f3d53a83b67cd5b125115bc39ef)) `+14 / -144 across 1 file(s)` - Aleksei Burmistrov
- add the user guide with installation and first run - ([f896b08](https://github.com/MrEhbr/yokoku/commit/f896b08346e8a87bf143dcafb5c0ffec663c1088)) `+390 / -0 across 10 file(s)` - Aleksei Burmistrov
- describe each page of the web UI - ([a1120c3](https://github.com/MrEhbr/yokoku/commit/a1120c32f7a4be20a3f87ece09ae70f4cb9ba446)) `+523 / -8 across 9 file(s)` - Aleksei Burmistrov
- describe the Transmission, Jellyfin and metadata integrations - ([7dace77](https://github.com/MrEhbr/yokoku/commit/7dace77bd71d553e206513e04db2fc3a3a0a2e29)) `+221 / -5 across 6 file(s)` - Aleksei Burmistrov
- describe the configuration - ([d5d997d](https://github.com/MrEhbr/yokoku/commit/d5d997d181ed2d8015fc40ed81b4c158cf4d5d9e)) `+302 / -5 across 6 file(s)` - Aleksei Burmistrov
- add the CLI reference - ([351c516](https://github.com/MrEhbr/yokoku/commit/351c516280eed64db0c638eec57025cec3538fd0)) `+236 / -6 across 8 file(s)` - Aleksei Burmistrov
- add troubleshooting - ([a20f71e](https://github.com/MrEhbr/yokoku/commit/a20f71e4751e558ab42220c7a713b81d293b2814)) `+118 / -1 across 2 file(s)` - Aleksei Burmistrov
- add contributing, security policy, issue templates and Dependabot - ([62a0b51](https://github.com/MrEhbr/yokoku/commit/62a0b5119c1b974b1cc49fb5207e1b6a47a7fb91)) `+208 / -0 across 7 file(s)` - Aleksei Burmistrov

### Features

- **(library)** read root folders from the config file and name them - ([2160e59](https://github.com/MrEhbr/yokoku/commit/2160e598c49cd96b869a615f97f24a54828738eb)) `+542 / -136 across 35 file(s)` - Aleksei Burmistrov

### Miscellaneous Chores

- drop requirement ids from comments - ([70edda4](https://github.com/MrEhbr/yokoku/commit/70edda45108a1de65f40bcd23d33bcc64ac67d72)) `+69 / -72 across 48 file(s)` - Aleksei Burmistrov
- cut rationale and fix stale comments - ([d28ece7](https://github.com/MrEhbr/yokoku/commit/d28ece784d5e4156e04d259a06ca549dd6984a92)) `+73 / -101 across 52 file(s)` - Aleksei Burmistrov

### Build

- **(deps)** bump the actions group with 4 updates (#1) - ([0fa9434](https://github.com/MrEhbr/yokoku/commit/0fa9434bbbe3c0179f4733fde6b3d0f8d3b23ab9)) `+12 / -12 across 4 file(s)` - dependabot[bot]
- **(deps)** bump the patch-and-minor group with 5 updates (#2) - ([674e576](https://github.com/MrEhbr/yokoku/commit/674e576f719894d74119d4947111055cef4879a6)) `+16 / -15 across 1 file(s)` - dependabot[bot]
- **(deps)** bump base64 from 0.22.1 to 0.23.1 (#4) - ([311d8e6](https://github.com/MrEhbr/yokoku/commit/311d8e682f2c5550d6e13ab43e7484b4ba0abba6)) `+2 / -2 across 2 file(s)` - dependabot[bot]
- **(deps)** bump gloo-timers from 0.3.0 to 0.4.0 (#3) - ([8fd0c9b](https://github.com/MrEhbr/yokoku/commit/8fd0c9bbe0f65dcfa7d5126dbae5c967c3e12663)) `+16 / -4 across 2 file(s)` - dependabot[bot]

### Statistics

- 17 commit(s) contributed to the release.
- 1 day(s) between first and last commit.
- 17 commit(s) parsed as conventional.
- Diff totals: +2774 / -524 across 198 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 1 day(s) since the previous release.

## [0.2.1](https://github.com/MrEhbr/yokoku/compare/v0.2.0..v0.2.1) - 2026-10-02

### CI/CD

- **(release)** install Nix so GoReleaser can hash the Nix package - ([25eb355](https://github.com/MrEhbr/yokoku/commit/25eb355b74ffa74b4219220aebc66c41ea24d248)) `+3 / -0 across 1 file(s)` - Aleksei Burmistrov

### Statistics

- 1 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 1 commit(s) parsed as conventional.
- Diff totals: +3 / -0 across 1 file change(s) (sum across commits, may double-count files touched in multiple commits).

## [0.2.0](https://github.com/MrEhbr/yokoku/compare/v0.1.1..v0.2.0) - 2026-10-02

### CI/CD

- **(release)** publish a Nix package to MrEhbr/nur-packages - ([1078f9e](https://github.com/MrEhbr/yokoku/commit/1078f9ea46223b3c36ffe657b146f50f01ef6569)) `+21 / -0 across 2 file(s)` - Aleksei Burmistrov

### Documentation

- describe yokoku in the CLI help and README - ([4addb34](https://github.com/MrEhbr/yokoku/commit/4addb34358e333b5f4ee607338fd3d280c34ba37)) `+2 / -2 across 2 file(s)` - Aleksei Burmistrov
- remove the design kit, requirements and architecture docs - ([5e71bf7](https://github.com/MrEhbr/yokoku/commit/5e71bf73a60379c4724b3a1288c382e45690cfea)) `+204 / -2465 across 22 file(s)` - Aleksei Burmistrov

### Features

- **(config)** [**breaking**] read environment variables with the YOKOKU__ prefix - ([21711dd](https://github.com/MrEhbr/yokoku/commit/21711ddad3d9b764d9416d9bd6d06ea11f7742ce)) `+70 / -69 across 17 file(s)` - Aleksei Burmistrov

### Refactoring

- **(infra)** use ring instead of aws-lc for TLS - ([3b6245a](https://github.com/MrEhbr/yokoku/commit/3b6245a472be0a36a7607b4327074cc233d3d013)) `+13 / -55 across 9 file(s)` - Aleksei Burmistrov

### Build

- **(deps)** pin wasm-bindgen to 0.2.127, which nixpkgs' dx bundles - ([f0cb1b5](https://github.com/MrEhbr/yokoku/commit/f0cb1b5fe71d79729b4ff49feda3685725b55a9a)) `+14 / -14 across 1 file(s)` - Aleksei Burmistrov
- **(docker)** ship ffprobe in the image - ([ebfd35f](https://github.com/MrEhbr/yokoku/commit/ebfd35f93e23da4ab2ee15f7fe1c4ea9eec7a833)) `+1 / -0 across 1 file(s)` - Aleksei Burmistrov
- **(release)** publish one checksums.txt - ([c5666a4](https://github.com/MrEhbr/yokoku/commit/c5666a467e2adeff07d9c07aadc0dfb8578271df)) `+1 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(release)** ship static musl binaries with mimalloc - ([38d2bd4](https://github.com/MrEhbr/yokoku/commit/38d2bd4048c7b9385c0da6094a2539be64efbc9c)) `+28 / -2 across 4 file(s)` - Aleksei Burmistrov
- add the musl targets to the toolchain - ([a23d03a](https://github.com/MrEhbr/yokoku/commit/a23d03a75328b4b125bd6a5bdd6f9471ae4629d3)) `+2 / -0 across 1 file(s)` - Aleksei Burmistrov

### Statistics

- 10 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 10 commit(s) parsed as conventional.
- Diff totals: +356 / -2608 across 60 file change(s) (sum across commits, may double-count files touched in multiple commits).

## [0.1.1](https://github.com/MrEhbr/yokoku/compare/v0.1.0..v0.1.1) - 2026-10-02

### CI/CD

- ignore commit hashes in changelog links for typos - ([998860e](https://github.com/MrEhbr/yokoku/commit/998860e95347378b0a6cdf1d3c0410dc1ac69825)) `+2 / -2 across 1 file(s)` - Aleksei Burmistrov

### Build

- **(web)** load the stylesheet with option_asset - ([9784457](https://github.com/MrEhbr/yokoku/commit/9784457356a237258fddd3e7e2522cd10143cb80)) `+6 / -3610 across 4 file(s)` - Aleksei Burmistrov

### Statistics

- 2 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 2 commit(s) parsed as conventional.
- Diff totals: +8 / -3612 across 5 file change(s) (sum across commits, may double-count files touched in multiple commits).

## [0.1.0] - 2026-10-02

### Bug Fixes

- **(cli)** exit quietly when stdout is closed - ([fc5ecd9](https://github.com/MrEhbr/yokoku/commit/fc5ecd962bc20fdbfe9b9ec5f2cbbf9334841a69)) `+95 / -45 across 11 file(s)` - Aleksei Burmistrov
- **(cli)** keep sqlx, reqwest and apalis quiet below warn by default - ([f44689c](https://github.com/MrEhbr/yokoku/commit/f44689c5729e8228861fc0f3e7973136b3171269)) `+1 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(db)** check the revision in the save's own upsert - ([a0b5aa7](https://github.com/MrEhbr/yokoku/commit/a0b5aa72c327be08502196c2edac0e73de22a79e)) `+89 / -40 across 6 file(s)` - Aleksei Burmistrov
- **(deps)** update h2 for RUSTSEC-2026-0258 - ([e3b071c](https://github.com/MrEhbr/yokoku/commit/e3b071c0d9c8be90a3c507d9dbc1760500f36b5e)) `+2 / -2 across 1 file(s)` - Aleksei Burmistrov
- **(detect)** read Jellyfin-style Title (Year) names as a whole - ([21c8a8e](https://github.com/MrEhbr/yokoku/commit/21c8a8eeef340abbc2cca0c72c99524a4b87d19d)) `+51 / -7 across 2 file(s)` - Aleksei Burmistrov
- **(detect)** match titles that differ only in word breaks - ([49317fd](https://github.com/MrEhbr/yokoku/commit/49317fd7ec408de7247b8eedbc9ff2d12567abf7)) `+92 / -1 across 6 file(s)` - Aleksei Burmistrov
- **(detect)** take the year nearest the file name - ([2fbf547](https://github.com/MrEhbr/yokoku/commit/2fbf54723160c73a68ab71765215dae9747a45eb)) `+7 / -1 across 2 file(s)` - Aleksei Burmistrov
- **(detect)** read episodes after a Jellyfin title, not inside it - ([d1c27d2](https://github.com/MrEhbr/yokoku/commit/d1c27d28a5150ba3aefdb352dfe8a0bc7552a0dd)) `+23 / -8 across 3 file(s)` - Aleksei Burmistrov
- **(domain)** ignore unfollowed specials in next, last and status - ([2f4c35a](https://github.com/MrEhbr/yokoku/commit/2f4c35a61215d2a9801f984ccd0e750e8710dce5)) `+78 / -11 across 5 file(s)` - Aleksei Burmistrov
- **(downloads)** take on torrents Yokoku added but never saved - ([48347c8](https://github.com/MrEhbr/yokoku/commit/48347c88edf329a037c46ea15c0fc8158c199697)) `+46 / -34 across 5 file(s)` - Aleksei Burmistrov
- **(events)** retry deliveries that were given up on - ([c64716e](https://github.com/MrEhbr/yokoku/commit/c64716ef700d161c97853f27c5a58d969640ea5d)) `+187 / -8 across 8 file(s)` - Aleksei Burmistrov
- **(fs)** let a panic in blocking file work reach its caller - ([6cb6d31](https://github.com/MrEhbr/yokoku/commit/6cb6d319effb715efff9cf0b6dd638249bdbb65c)) `+20 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(jobs)** log failed jobs in a span per tick - ([633d23c](https://github.com/MrEhbr/yokoku/commit/633d23cfa7a06add8c9414832135f81e86b52b37)) `+67 / -3 across 3 file(s)` - Aleksei Burmistrov
- **(just)** run the yokoku binary - ([89f5624](https://github.com/MrEhbr/yokoku/commit/89f5624a94a8ccd02e8ba5cdcbb09a0fdc7dda4f)) `+1 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(library)** link files where media holds them now - ([7869e9e](https://github.com/MrEhbr/yokoku/commit/7869e9ecf9f58ec5a9110b051d6b50a44808018f)) `+134 / -27 across 7 file(s)` - Aleksei Burmistrov
- **(media)** keep the files a failed import already placed - ([9488675](https://github.com/MrEhbr/yokoku/commit/9488675a4ab34c11728894f9bc82078eb657a3ac)) `+111 / -33 across 3 file(s)` - Aleksei Burmistrov
- **(media)** commit a deleted file before removing its subtitles and folder - ([2baa96e](https://github.com/MrEhbr/yokoku/commit/2baa96ef6764f0138cbbb83482cce9a828b77be6)) `+36 / -11 across 3 file(s)` - Aleksei Burmistrov
- **(media)** requeue interrupted imports under the library lock - ([ddfbb70](https://github.com/MrEhbr/yokoku/commit/ddfbb70b45b15d316a52e4cecb9a63ed4f0e6fb6)) `+52 / -14 across 5 file(s)` - Aleksei Burmistrov
- **(media)** keep renaming when an old folder cannot be removed - ([469ff88](https://github.com/MrEhbr/yokoku/commit/469ff883197e76531f3e893a4b7ef02669c719aa)) `+30 / -5 across 3 file(s)` - Aleksei Burmistrov
- **(media)** compare contents before treating a destination as already placed - ([8aef45e](https://github.com/MrEhbr/yokoku/commit/8aef45e6dbad17d9070a47d5f021f3b53588269c)) `+74 / -3 across 5 file(s)` - Aleksei Burmistrov
- **(media)** keep the replaced file until its replacement is placed - ([cdfadd4](https://github.com/MrEhbr/yokoku/commit/cdfadd433b4b18ae4770471cf6c05bf5cf7d76d2)) `+85 / -20 across 2 file(s)` - Aleksei Burmistrov
- **(media)** release kept files when their item is removed - ([8fa1bf2](https://github.com/MrEhbr/yokoku/commit/8fa1bf2cf59771bc6b90e17b268e0daa08745bfb)) `+42 / -14 across 4 file(s)` - Aleksei Burmistrov
- **(media)** show files whose folder was removed outside the app - ([bab6463](https://github.com/MrEhbr/yokoku/commit/bab6463ab3cf1aff0c550a8e17b46fd5c8a3bd47)) `+20 / -4 across 2 file(s)` - Aleksei Burmistrov
- **(metadata)** skip TVDB title aliases when picking the translated title - ([e865bee](https://github.com/MrEhbr/yokoku/commit/e865bee7c9ca2cd70710b29b4ae038cc28e541cc)) `+7 / -3 across 2 file(s)` - Aleksei Burmistrov
- **(naming)** keep one year for titles that already end in it - ([962dcc4](https://github.com/MrEhbr/yokoku/commit/962dcc435d52043a6c08764d3f2f08f11753d190)) `+65 / -20 across 6 file(s)` - Aleksei Burmistrov
- **(release)** [**breaking**] write web asset paths into release binaries and ship public/ - ([8f4ef72](https://github.com/MrEhbr/yokoku/commit/8f4ef726a882acc5295a755813663e5260e9ef42)) `+109 / -8 across 7 file(s)` - Aleksei Burmistrov
- **(test)** run a service test's scheduled jobs only when it asks - ([313c0b2](https://github.com/MrEhbr/yokoku/commit/313c0b2ca92449f05920349c1735f1c63fd60870)) `+16 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(test)** generate subtitle video names as the naming patterns do - ([b6b6ffa](https://github.com/MrEhbr/yokoku/commit/b6b6ffa28f926f1e235ef742a0f05a66664139ce)) `+1 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(web)** show only the server's message when an import retry fails - ([d1872c2](https://github.com/MrEhbr/yokoku/commit/d1872c22199a1b890c82172c774cf0efd1f077f3)) `+5 / -2 across 1 file(s)` - Aleksei Burmistrov
- **(web)** let select lists overflow a dialog instead of scrolling it - ([556d912](https://github.com/MrEhbr/yokoku/commit/556d91249c02e15250a6b3f83b7f2361fa485698)) `+1 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(web)** empty a combobox before the caret lands in its chosen text - ([529565a](https://github.com/MrEhbr/yokoku/commit/529565a4606f7a422a3704ff601830ae3fe7295b)) `+17 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(web)** keep a detail page's backdrop short enough to show the next episode - ([b176829](https://github.com/MrEhbr/yokoku/commit/b176829c9974ae272814729ee7ccddd1e72f49bf)) `+10 / -9 across 3 file(s)` - Aleksei Burmistrov
- **(web)** merge a caller's class into Label's and Badge's own - ([e62377f](https://github.com/MrEhbr/yokoku/commit/e62377fe92f8a0632be17802c43eb12014ba20d4)) `+15 / -13 across 2 file(s)` - Aleksei Burmistrov
- **(web)** keep a dialog's styling when it isn't wide - ([cd30717](https://github.com/MrEhbr/yokoku/commit/cd30717c0121aaf4a45bad4620aadab086807c02)) `+2 / -2 across 2 file(s)` - Aleksei Burmistrov
- **(web)** list an item's files by episode number - ([63af8e9](https://github.com/MrEhbr/yokoku/commit/63af8e961f264882b2b64779d2f791f317ddcca4)) `+31 / -6 across 2 file(s)` - Aleksei Burmistrov
- stop concurrent saves from undoing each other - ([72d85e4](https://github.com/MrEhbr/yokoku/commit/72d85e407706c908a443abd0c6b9b5b47ad77a51)) `+337 / -115 across 30 file(s)` - Aleksei Burmistrov
- log job and delivery failures with their causes in root spans - ([cb9e550](https://github.com/MrEhbr/yokoku/commit/cb9e550aeab2a7c4291569c5a59ea207b8d35d32)) `+38 / -13 across 2 file(s)` - Aleksei Burmistrov
- move file targets with renumbered episodes - ([1c7eb07](https://github.com/MrEhbr/yokoku/commit/1c7eb070c5013d875f3ddaf01950b2a75ec38434)) `+291 / -29 across 12 file(s)` - Aleksei Burmistrov
- time out Transmission and Jellyfin requests - ([5712040](https://github.com/MrEhbr/yokoku/commit/571204043b938afcfacf355ff542ca61bd421cce)) `+78 / -6 across 3 file(s)` - Aleksei Burmistrov

### CI/CD

- ship the web assets with releases and the image - ([02d9180](https://github.com/MrEhbr/yokoku/commit/02d91803a791a5cf1a0890ce187eecea5d458bb7)) `+27 / -12 across 3 file(s)` - Aleksei Burmistrov
- build the stylesheet and fix the typos check - ([ea6cc19](https://github.com/MrEhbr/yokoku/commit/ea6cc19937573dcf293e778aea33085b5afcfd9c)) `+21 / -2 across 3 file(s)` - Aleksei Burmistrov

### Documentation

- **(web)** add the topcoat development guide - ([b711b63](https://github.com/MrEhbr/yokoku/commit/b711b63fbc1c56b2f77f0d31b0ee07d54cf1dad7)) `+90 / -0 across 1 file(s)` - Aleksei Burmistrov
- add architecture document - ([35a7a7a](https://github.com/MrEhbr/yokoku/commit/35a7a7aa45562b0dc50aa73472e502f4256e60f9)) `+357 / -0 across 1 file(s)` - Aleksei Burmistrov
- drop the sqlx transaction requirement from the event log decision - ([1e9af4a](https://github.com/MrEhbr/yokoku/commit/1e9af4a721a126086acb3d8ce44731a952b898d1)) `+1 / -1 across 1 file(s)` - Aleksei Burmistrov
- attribute TMDB and TheTVDB - ([fb6940c](https://github.com/MrEhbr/yokoku/commit/fb6940cc31fcc90af7316da14d4ddcf980c8baf5)) `+17 / -1 across 3 file(s)` - Aleksei Burmistrov
- describe the service and the CLI as its interfaces - ([ced654c](https://github.com/MrEhbr/yokoku/commit/ced654c21b731616dc87eeb6d20be3e445c31c16)) `+38 / -21 across 3 file(s)` - Aleksei Burmistrov
- use the jellyfin command as the README's worked example - ([859adc7](https://github.com/MrEhbr/yokoku/commit/859adc7fc59fde17c5c0180786b434eb6cc8e46e)) `+9 / -7 across 1 file(s)` - Aleksei Burmistrov
- map where each feature lives and follow the crate moves - ([536db71](https://github.com/MrEhbr/yokoku/commit/536db71846222353671e3b695c535de564cb02c4)) `+81 / -31 across 2 file(s)` - Aleksei Burmistrov
- point readme at config crate for command config sections - ([4c79da2](https://github.com/MrEhbr/yokoku/commit/4c79da28ff7b23748df1d5ff7a785bd03733bf74)) `+2 / -2 across 1 file(s)` - Aleksei Burmistrov
- document web interactivity model and form rules - ([31917d3](https://github.com/MrEhbr/yokoku/commit/31917d33bd60116971f99c890f5d90a01e07bba0)) `+26 / -7 across 1 file(s)` - Aleksei Burmistrov
- record topcoat patterns from the review and live spikes - ([77c1b0a](https://github.com/MrEhbr/yokoku/commit/77c1b0a6bce15ea8925b64da61e78ea6dca50286)) `+8 / -3 across 1 file(s)` - Aleksei Burmistrov
- remove the navigability audit - ([1d0804f](https://github.com/MrEhbr/yokoku/commit/1d0804f0c90cadff58c180cbe650f50b63dd3a11)) `+0 / -449 across 1 file(s)` - Aleksei Burmistrov
- describe the web crate layout and how the service serves it - ([2e6c929](https://github.com/MrEhbr/yokoku/commit/2e6c9299024c9dbacb38ec9c6d23ac3ec1b7ca80)) `+31 / -10 across 2 file(s)` - Aleksei Burmistrov
- review the web crate for idiomatic Rust and Dioxus - ([fab50b3](https://github.com/MrEhbr/yokoku/commit/fab50b3c7e4c271cc14a2d61143c42f51ca12604)) `+728 / -0 across 1 file(s)` - Aleksei Burmistrov
- record the outcome of each web idiom finding - ([1e72e3e](https://github.com/MrEhbr/yokoku/commit/1e72e3e6d4cf43860c20bbb55dff86e9b7947968)) `+24 / -0 across 1 file(s)` - Aleksei Burmistrov
- review the workspace's tests - ([d616e50](https://github.com/MrEhbr/yokoku/commit/d616e503a3039931ec543b41707785d29babd598)) `+557 / -0 across 1 file(s)` - Aleksei Burmistrov
- record the outcome of each test finding - ([719065e](https://github.com/MrEhbr/yokoku/commit/719065ec4ff9d8f40ab622a99d64a5fc5643818e)) `+33 / -0 across 1 file(s)` - Aleksei Burmistrov
- point the test review at the rebased commits - ([560da63](https://github.com/MrEhbr/yokoku/commit/560da6340de1835b73ba71061d18b2820ec91f4a)) `+14 / -14 across 1 file(s)` - Aleksei Burmistrov
- describe the domain, core, infra layout - ([a130e32](https://github.com/MrEhbr/yokoku/commit/a130e32c4cce592dc1174a135cb756bc286c71c0)) `+101 / -107 across 2 file(s)` - Aleksei Burmistrov
- show how to stop the services and drop the old test review - ([6665333](https://github.com/MrEhbr/yokoku/commit/66653332c620ea27ff313ece1d6fb85909f581d0)) `+1 / -590 across 2 file(s)` - Aleksei Burmistrov

### Features

- **(cli)** add list, show, monitor, numbering and remove - ([cdc55fd](https://github.com/MrEhbr/yokoku/commit/cdc55fd41d414df76ffe80ec1c0e6e8b700f7bac)) `+778 / -9 across 22 file(s)` - Aleksei Burmistrov
- **(cli)** add search, add and refresh - ([efd3014](https://github.com/MrEhbr/yokoku/commit/efd3014af0d72060397951382d456705e5373e86)) `+396 / -4 across 12 file(s)` - Aleksei Burmistrov
- **(cli)** add root, scan and review commands - ([4a9b847](https://github.com/MrEhbr/yokoku/commit/4a9b847dfd18a0b9f7f37969517ba4a7771f169b)) `+432 / -7 across 12 file(s)` - Aleksei Burmistrov
- **(cli)** add rename with preview - ([74b90a0](https://github.com/MrEhbr/yokoku/commit/74b90a045f38feaf789a5e29a91192d8772f057d)) `+123 / -3 across 8 file(s)` - Aleksei Burmistrov
- **(cli)** add download test, add, list and sync - ([2b73c49](https://github.com/MrEhbr/yokoku/commit/2b73c49743338332638cc133d0217d56afb60175)) `+368 / -3 across 11 file(s)` - Aleksei Burmistrov
- **(cli)** add serve - ([ee267b1](https://github.com/MrEhbr/yokoku/commit/ee267b1ff307a138d1ad841f6f2f439534031ce3)) `+129 / -7 across 9 file(s)` - Aleksei Burmistrov
- **(cli)** delete files, recycle them, and clean the recycle folder - ([0be4fb8](https://github.com/MrEhbr/yokoku/commit/0be4fb8a734412309656c95a597cde1d3caa5044)) `+196 / -14 across 13 file(s)` - Aleksei Burmistrov
- **(cli)** rescan Jellyfin after library changes - ([4b5292e](https://github.com/MrEhbr/yokoku/commit/4b5292e1aef1427be4807301aa1caf7579dfc425)) `+206 / -41 across 15 file(s)` - Aleksei Burmistrov
- **(cli)** show file details and probe files with ffprobe - ([964e3ef](https://github.com/MrEhbr/yokoku/commit/964e3ef69d81c63cc6ec423355133e226ab7e5dd)) `+225 / -9 across 9 file(s)` - Aleksei Burmistrov
- **(cli)** name library files with configurable patterns - ([d12e531](https://github.com/MrEhbr/yokoku/commit/d12e5311eb2c1ac8716f4a1a7ae7ccc9ae8b5fe5)) `+77 / -5 across 5 file(s)` - Aleksei Burmistrov
- **(cli)** store settings in the database over the config file - ([10d2be2](https://github.com/MrEhbr/yokoku/commit/10d2be2cdd0bc354c6519b69618c33675d106f11)) `+324 / -10 across 10 file(s)` - Aleksei Burmistrov
- **(cli)** ask before deleting files - ([57400d5](https://github.com/MrEhbr/yokoku/commit/57400d532d0539b65383dc381082e9cdc3408dab)) `+105 / -14 across 7 file(s)` - Aleksei Burmistrov
- **(cli)** read secrets inline or from files and allow storing them - ([77ffdd5](https://github.com/MrEhbr/yokoku/commit/77ffdd5b0313adb018be0b073ced1f28688f7847)) `+219 / -79 across 12 file(s)` - Aleksei Burmistrov
- **(cli)** color command output by meaning - ([511cd6f](https://github.com/MrEhbr/yokoku/commit/511cd6f8295f7098245c9cc8f280e74de94c8467)) `+276 / -213 across 27 file(s)` - Aleksei Burmistrov
- **(cli)** [**breaking**] remove the feature commands the web UI replaces - ([b506e10](https://github.com/MrEhbr/yokoku/commit/b506e10b6d610c0c6f6bf9cc4cf84cde15564160)) `+73 / -2165 across 26 file(s)` - Aleksei Burmistrov
- **(cli)** leave event delivery to the service - ([4eb3daf](https://github.com/MrEhbr/yokoku/commit/4eb3daf8f961881085e11fead6a6db3a8c0a1aba)) `+14 / -50 across 4 file(s)` - Aleksei Burmistrov
- **(config)** read settings each time they are used - ([3160092](https://github.com/MrEhbr/yokoku/commit/31600922bf0e0e29ad2a5f71eee57ab5c3306ffc)) `+595 / -391 across 59 file(s)` - Aleksei Burmistrov
- **(config)** show secrets masked instead of redacted - ([160b9c3](https://github.com/MrEhbr/yokoku/commit/160b9c3dff3da694045e7f6e5347868bdd6e9685)) `+515 / -24 across 9 file(s)` - Aleksei Burmistrov
- **(config)** make how often events from other processes are checked a setting - ([733a3b3](https://github.com/MrEhbr/yokoku/commit/733a3b3bcd99069bcb74556cc8fe7c0e6e9530a9)) `+19 / -4 across 4 file(s)` - Aleksei Burmistrov
- **(db)** add series and movie repositories - ([739730a](https://github.com/MrEhbr/yokoku/commit/739730ad595c1cfa4dfdb1c411cc5278514a4176)) `+803 / -4 across 16 file(s)` - Aleksei Burmistrov
- **(db)** store alternate titles of series and movies - ([d48bacf](https://github.com/MrEhbr/yokoku/commit/d48bacfd36e1e86b7ffdeefa477386eaca3ed4b4)) `+72 / -19 across 19 file(s)` - Aleksei Burmistrov
- **(db)** report a second download of a stored torrent as a conflict - ([59eb038](https://github.com/MrEhbr/yokoku/commit/59eb038a98c1dec30880a67fe23e1f9173f4802c)) `+29 / -8 across 3 file(s)` - Aleksei Burmistrov
- **(db)** store the streams of library files - ([b0f591d](https://github.com/MrEhbr/yokoku/commit/b0f591d989ae5c3ddbcd6140b6d367034bb51282)) `+336 / -4 across 8 file(s)` - Aleksei Burmistrov
- **(db)** store settings by key - ([5e06672](https://github.com/MrEhbr/yokoku/commit/5e06672e7ceac443ed594a1d7578cb5d4476dde7)) `+52 / -0 across 4 file(s)` - Aleksei Burmistrov
- **(detect)** parse release names - ([a7ed921](https://github.com/MrEhbr/yokoku/commit/a7ed921bd5a869104f93f8a0127c659e2be12c3b)) `+335 / -0 across 7 file(s)` - Aleksei Burmistrov
- **(detect)** classify download files - ([e0639eb](https://github.com/MrEhbr/yokoku/commit/e0639eb81080376888a82cc43a7422da20dae78e)) `+382 / -0 across 6 file(s)` - Aleksei Burmistrov
- **(detect)** plan imports against the library - ([d23ebc0](https://github.com/MrEhbr/yokoku/commit/d23ebc091d32d0ee03e51a52e7b13bacf98e1dc7)) `+752 / -2 across 10 file(s)` - Aleksei Burmistrov
- **(detect)** match alternate titles - ([f39437f](https://github.com/MrEhbr/yokoku/commit/f39437f2e54a7f0242cf65b0338a4d18bd532f77)) `+15 / -8 across 3 file(s)` - Aleksei Burmistrov
- **(detect)** [**breaking**] stop reading Russian season and episode words - ([99a4782](https://github.com/MrEhbr/yokoku/commit/99a4782ac653dffd8ec6e9fb37820c090c2a6cee)) `+8 / -46 across 3 file(s)` - Aleksei Burmistrov
- **(detect)** read any ISO 639 subtitle language with isolang - ([ca8d569](https://github.com/MrEhbr/yokoku/commit/ca8d569b46903af00756a8ae2ec5ed173fedfcab)) `+71 / -64 across 5 file(s)` - Aleksei Burmistrov
- **(domain)** add series and movie catalog model - ([ef63d69](https://github.com/MrEhbr/yokoku/commit/ef63d690ae60601513a78b2de8c6aa5c98227d06)) `+798 / -9 across 11 file(s)` - Aleksei Burmistrov
- **(domain)** tell whether two file targets overlap - ([34bc83a](https://github.com/MrEhbr/yokoku/commit/34bc83a116a8d068a18802f0af4b82c4daf22e2e)) `+48 / -0 across 2 file(s)` - Aleksei Burmistrov
- **(domain)** parse episode spans like S01E01-E03 - ([a38c7ff](https://github.com/MrEhbr/yokoku/commit/a38c7ffae9ecf1bcb918b543b2e2145977e9a149)) `+49 / -3 across 3 file(s)` - Aleksei Burmistrov
- **(domain)** parse ids from their UUID text - ([78cfd12](https://github.com/MrEhbr/yokoku/commit/78cfd123639388f5819e21d1f1b30dafb5cc122f)) `+24 / -1 across 2 file(s)` - Aleksei Burmistrov
- **(domain)** show string enums through Display - ([cad2efe](https://github.com/MrEhbr/yokoku/commit/cad2efe1a6f9e90f3bea8369653b49c11e79327a)) `+62 / -2 across 6 file(s)` - Aleksei Burmistrov
- **(domain)** describe events, streams and subtitle tags through Display - ([dd3461e](https://github.com/MrEhbr/yokoku/commit/dd3461ea89f21d8c8176da5757b35ce0a3ea1250)) `+116 / -3 across 3 file(s)` - Aleksei Burmistrov
- **(downloads)** add, sync and list torrents - ([8daff84](https://github.com/MrEhbr/yokoku/commit/8daff84c45cfbf48bc513f609a1984355b93370b)) `+833 / -1 across 16 file(s)` - Aleksei Burmistrov
- **(downloads)** record when a download's files reach the library - ([1f99170](https://github.com/MrEhbr/yokoku/commit/1f99170ff64b842e38723af48f18a4f653dd324c)) `+84 / -13 across 8 file(s)` - Aleksei Burmistrov
- **(downloads)** remove imported torrents once seeding is finished - ([9794855](https://github.com/MrEhbr/yokoku/commit/97948558c2338c72b3d1674b2896babe5bb99cfb)) `+185 / -25 across 14 file(s)` - Aleksei Burmistrov
- **(downloads)** pick up torrents added directly in Transmission - ([4ab7327](https://github.com/MrEhbr/yokoku/commit/4ab7327d841bfaacd26a2e6a79a6ce72e7d495ab)) `+204 / -30 across 8 file(s)` - Aleksei Burmistrov
- **(events)** add file and import events - ([f95c363](https://github.com/MrEhbr/yokoku/commit/f95c363a7befdd43b93be2df213e1162c042844c)) `+195 / -14 across 10 file(s)` - Aleksei Burmistrov
- **(events)** let a delivery catch up with the log and return - ([2c90d10](https://github.com/MrEhbr/yokoku/commit/2c90d1003cb5108e61b90970be3b853150de73d9)) `+33 / -3 across 2 file(s)` - Aleksei Burmistrov
- **(events)** add FileRenamed - ([4a03454](https://github.com/MrEhbr/yokoku/commit/4a03454a48b8a3e1424f13f54af65872eb67989e)) `+20 / -1 across 2 file(s)` - Aleksei Burmistrov
- **(events)** add TorrentAdded and DownloadCompleted - ([cd5926c](https://github.com/MrEhbr/yokoku/commit/cd5926cd06e296f19a2eac62b2c14fb70d625a50)) `+63 / -4 across 4 file(s)` - Aleksei Burmistrov
- **(events)** add ImportFailed and the Replaced delete reason - ([8e10f13](https://github.com/MrEhbr/yokoku/commit/8e10f131800dd4630d4e2fb219afa9fe2051f8df)) `+18 / -2 across 2 file(s)` - Aleksei Burmistrov
- **(events)** say which items an event concerns - ([e5494a8](https://github.com/MrEhbr/yokoku/commit/e5494a89cbcfeb04a2698122441104af6d9a367d)) `+158 / -22 across 12 file(s)` - Aleksei Burmistrov
- **(events)** publish events after the change they describe - ([e4d4705](https://github.com/MrEhbr/yokoku/commit/e4d47050f932b2f795de8062dd73be0e4f2fd8fe)) `+158 / -4 across 8 file(s)` - Aleksei Burmistrov
- **(events)** spool events the log refuses and replay them - ([46f6fc6](https://github.com/MrEhbr/yokoku/commit/46f6fc66fd857991f3dab56fbd3f0348cda9be7f)) `+459 / -56 across 18 file(s)` - Aleksei Burmistrov
- **(events)** follow a command through its events with a correlation id - ([9060d05](https://github.com/MrEhbr/yokoku/commit/9060d054679ddf1bae3121be2b6fb068862a2d16)) `+331 / -123 across 26 file(s)` - Aleksei Burmistrov
- **(events)** keep refused events in memory - ([dcfff45](https://github.com/MrEhbr/yokoku/commit/dcfff45f63993d364638b617ba962b25da70f147)) `+177 / -507 across 27 file(s)` - Aleksei Burmistrov
- **(integrations)** rescan the media server after library changes - ([6dbcbc2](https://github.com/MrEhbr/yokoku/commit/6dbcbc20febf7fcd4c640359f6b13bf81b37ba51)) `+366 / -1 across 12 file(s)` - Aleksei Burmistrov
- **(integrations)** sync watched files from the Jellyfin user's played items - ([92e7573](https://github.com/MrEhbr/yokoku/commit/92e75734adcc561019e8cada7c63ebf6e57e9e72)) `+760 / -16 across 20 file(s)` - Aleksei Burmistrov
- **(jobs)** sync downloads on a cron schedule - ([89b8815](https://github.com/MrEhbr/yokoku/commit/89b8815d03663ea87342f4d90c07f73c1b979ff1)) `+226 / -24 across 4 file(s)` - Aleksei Burmistrov
- **(jobs)** refresh metadata and scan root folders on a schedule - ([49a2f3a](https://github.com/MrEhbr/yokoku/commit/49a2f3ae73bdf5d8a84d196c87f4423c0b16694d)) `+62 / -14 across 7 file(s)` - Aleksei Burmistrov
- **(jobs)** sync downloads every 5 s while one is active - ([df7ef18](https://github.com/MrEhbr/yokoku/commit/df7ef18886efc6fee17ad405704cf2e83c43dd2c)) `+65 / -1 across 6 file(s)` - Aleksei Burmistrov
- **(jobs)** apply a changed schedule while the service runs - ([846275c](https://github.com/MrEhbr/yokoku/commit/846275c1fe0c3bb2db9f4b0f5d9edbb3245b52db)) `+93 / -50 across 6 file(s)` - Aleksei Burmistrov
- **(library)** add catalog and metadata sync use cases - ([e548f9f](https://github.com/MrEhbr/yokoku/commit/e548f9f4fedb7db70152e34f0bf0b1d8a663b0d9)) `+911 / -7 across 13 file(s)` - Aleksei Burmistrov
- **(library)** track media files from file events - ([1746ab4](https://github.com/MrEhbr/yokoku/commit/1746ab41341d3cf2626c1a2d95dfce56f847514b)) `+190 / -1 across 4 file(s)` - Aleksei Burmistrov
- **(library)** count a series' episode files and name a movie's file status - ([f8bec7f](https://github.com/MrEhbr/yokoku/commit/f8bec7fbb64938e65c505d0b9bd17121ad6425ef)) `+104 / -21 across 7 file(s)` - Aleksei Burmistrov
- **(library)** carry a season's monitoring to its episodes - ([f415e36](https://github.com/MrEhbr/yokoku/commit/f415e367ee55ef710d988661dbf806f3a53f9dd6)) `+36 / -2 across 3 file(s)` - Aleksei Burmistrov
- **(library)** show and filter by watched state - ([854bf73](https://github.com/MrEhbr/yokoku/commit/854bf73a852d96cab8d01580cd41ca331821983d)) `+351 / -60 across 17 file(s)` - Aleksei Burmistrov
- **(library)** group the library by root folder - ([3f683bf](https://github.com/MrEhbr/yokoku/commit/3f683bf1efbaa84c59a237af643412b0d5fb48a6)) `+126 / -11 across 4 file(s)` - Aleksei Burmistrov
- **(media)** add root folders, scan and review - ([df954ba](https://github.com/MrEhbr/yokoku/commit/df954ba10d0f20b0b2c7b4a5cccf53df50748d98)) `+1956 / -5 across 25 file(s)` - Aleksei Burmistrov
- **(media)** rename library files with a preview - ([b077ddc](https://github.com/MrEhbr/yokoku/commit/b077ddc4dd639c842ba0d5a7d9b39c28cc19f81d)) `+420 / -6 across 10 file(s)` - Aleksei Burmistrov
- **(media)** track where imports come from and how far they got - ([48aa087](https://github.com/MrEhbr/yokoku/commit/48aa0873fbd62dd66a20a3706fab4ba6cf9c9316)) `+337 / -41 across 11 file(s)` - Aleksei Burmistrov
- **(media)** plan an import when a download finishes - ([e1ec04e](https://github.com/MrEhbr/yokoku/commit/e1ec04e9ad7d72f3563fcfea174991b217a67e20)) `+283 / -3 across 4 file(s)` - Aleksei Burmistrov
- **(media)** place approved imports in the library - ([0351a17](https://github.com/MrEhbr/yokoku/commit/0351a17b0332684a80dc8b5ac6121796c30a5ead)) `+456 / -0 across 5 file(s)` - Aleksei Burmistrov
- **(media)** delete or recycle library files - ([40f2a83](https://github.com/MrEhbr/yokoku/commit/40f2a834747674537c506c4d1aff9a04f34dc291)) `+295 / -0 across 5 file(s)` - Aleksei Burmistrov
- **(media)** hold the library lock while files change - ([beccfef](https://github.com/MrEhbr/yokoku/commit/beccfefa680bf7119a49ade07980f49acd1a0988)) `+109 / -20 across 8 file(s)` - Aleksei Burmistrov
- **(media)** name the download that files were imported from - ([539150a](https://github.com/MrEhbr/yokoku/commit/539150aaaa23d08746432211e9785423edf44cad)) `+29 / -7 across 6 file(s)` - Aleksei Burmistrov
- **(media)** probe new library files and show their details - ([3874b08](https://github.com/MrEhbr/yokoku/commit/3874b08beb522f6499e99dc33c2141b4e477fe5b)) `+236 / -1 across 4 file(s)` - Aleksei Burmistrov
- **(media)** [**breaking**] give every item a root and a fixed folder, scan only item folders - ([8b96148](https://github.com/MrEhbr/yokoku/commit/8b96148dce10a0e99b20a7bea94772a5748a0ba8)) `+944 / -398 across 47 file(s)` - Aleksei Burmistrov
- **(media)** [**breaking**] remove the recycle folder - ([7ee6a88](https://github.com/MrEhbr/yokoku/commit/7ee6a8844a5e573c27a68cab0e139a5526947b04)) `+46 / -310 across 23 file(s)` - Aleksei Burmistrov
- **(media,detect)** describe skip reasons and review conflicts through Display - ([010bda7](https://github.com/MrEhbr/yokoku/commit/010bda7d5f3223c684e001497a4f4636b32dff0c)) `+21 / -116 across 4 file(s)` - Aleksei Burmistrov
- **(metadata)** add TMDB client - ([9f501c1](https://github.com/MrEhbr/yokoku/commit/9f501c177e910e4d5733f29def9fa949cc4f2eef)) `+5694 / -15 across 16 file(s)` - Aleksei Burmistrov
- **(metadata)** fetch alternate titles from TMDB - ([c86dd37](https://github.com/MrEhbr/yokoku/commit/c86dd37a0fdb43e720587a112026849b28a8a090)) `+344 / -23 across 8 file(s)` - Aleksei Burmistrov
- **(metadata)** time out, retry and rate limit requests - ([b73d947](https://github.com/MrEhbr/yokoku/commit/b73d9473f7a045498b11ca5b9584be233f1ea37d)) `+294 / -37 across 9 file(s)` - Aleksei Burmistrov
- **(metadata)** add TheTVDB as an optional series source - ([b1fc67d](https://github.com/MrEhbr/yokoku/commit/b1fc67d4b97591f7e5c8039b6b5e4e2e9b8f20fc)) `+757 / -10 across 16 file(s)` - Aleksei Burmistrov
- **(naming)** add Jellyfin naming templates - ([694d5e8](https://github.com/MrEhbr/yokoku/commit/694d5e86e4e5e14c40ae41609e88183396ad196e)) `+773 / -6 across 15 file(s)` - Aleksei Burmistrov
- **(nix)** run Jellyfin and Transmission for development and integration tests - ([ac038bb](https://github.com/MrEhbr/yokoku/commit/ac038bb11943b69589467d2ff00bdb28be925e1c)) `+479 / -39 across 10 file(s)` - Aleksei Burmistrov
- **(review)** match imports in a table that keeps partial matches - ([cc29a06](https://github.com/MrEhbr/yokoku/commit/cc29a068f167dbfe4ec9c8b7114c0ce36881291c)) `+1397 / -663 across 25 file(s)` - Aleksei Burmistrov
- **(settings)** reload a running service when settings change - ([bee7e67](https://github.com/MrEhbr/yokoku/commit/bee7e676f4159cabb92c1203d108bbc28f43a085)) `+95 / -9 across 10 file(s)` - Aleksei Burmistrov
- **(settings)** show every setting, read-only when it needs a restart - ([d8c1dfe](https://github.com/MrEhbr/yokoku/commit/d8c1dfe23becfaadb5e93c84c97ce7ecd0896aed)) `+343 / -88 across 19 file(s)` - Aleksei Burmistrov
- **(settings)** mark settings set by an environment variable as locked - ([cece5b7](https://github.com/MrEhbr/yokoku/commit/cece5b7f3e10f01a0a1c0aa805e449917356e29a)) `+15 / -3 across 1 file(s)` - Aleksei Burmistrov
- **(system)** list a folder, rename safely and prune empty folders - ([8fd7e9f](https://github.com/MrEhbr/yokoku/commit/8fd7e9f7400f0a324e62b8d8522b1c1440ec9125)) `+143 / -5 across 3 file(s)` - Aleksei Burmistrov
- **(system)** stat, hard-link, copy and remove files - ([031cec9](https://github.com/MrEhbr/yokoku/commit/031cec9a2cc1e1f0319191e5a181b474cb287425)) `+133 / -4 across 3 file(s)` - Aleksei Burmistrov
- **(system)** list folders and remove folder trees - ([ccb9a9a](https://github.com/MrEhbr/yokoku/commit/ccb9a9ab3f6b96ee48ce008e59855aecf143ea65)) `+46 / -0 across 3 file(s)` - Aleksei Burmistrov
- **(system)** add the Jellyfin client - ([b343579](https://github.com/MrEhbr/yokoku/commit/b34357949f2c07d042c764ad0067cb1845be0895)) `+121 / -0 across 5 file(s)` - Aleksei Burmistrov
- **(system)** lock the library with a lock file - ([d4d0aeb](https://github.com/MrEhbr/yokoku/commit/d4d0aebad19c1df08676e9da965b5f9803908edd)) `+83 / -3 across 6 file(s)` - Aleksei Burmistrov
- **(system)** read file streams with ffprobe - ([6e6f0d1](https://github.com/MrEhbr/yokoku/commit/6e6f0d1b11741c04eea936efd6b7da6d21bd5147)) `+371 / -2 across 5 file(s)` - Aleksei Burmistrov
- **(transmission)** add the Transmission RPC client - ([e7764e7](https://github.com/MrEhbr/yokoku/commit/e7764e7baa7c8bc0d3d251ad9ae26535f51a4790)) `+552 / -1 across 9 file(s)` - Aleksei Burmistrov
- **(transmission)** list all torrents, report finished seeding and remove torrents - ([b1d4718](https://github.com/MrEhbr/yokoku/commit/b1d4718021ac2d1699941d53a7c71d32ad201e6f)) `+118 / -3 across 7 file(s)` - Aleksei Burmistrov
- **(web)** restyle components to the Paper design system - ([40e114f](https://github.com/MrEhbr/yokoku/commit/40e114f989b8a88f2153940224ca962187d1acbe)) `+977 / -387 across 36 file(s)` - Aleksei Burmistrov
- **(web)** add Yokoku widgets on the Paper components - ([09589cf](https://github.com/MrEhbr/yokoku/commit/09589cfcace80899d31ae120d65bc6240a708f83)) `+616 / -26 across 11 file(s)` - Aleksei Burmistrov
- **(web)** route pages through the app layout - ([c05f831](https://github.com/MrEhbr/yokoku/commit/c05f831354a9bdb097f9e7b3cbdc65ce3b0dbaef)) `+236 / -186 across 13 file(s)` - Aleksei Burmistrov
- **(web)** rebuild the gallery as per-component stories - ([2b17c63](https://github.com/MrEhbr/yokoku/commit/2b17c63a20092940eb32c04183fac450fcf9b0c8)) `+1355 / -693 across 12 file(s)` - Aleksei Burmistrov
- **(web)** [**breaking**] replace the topcoat UI with a Dioxus design system - ([74573f8](https://github.com/MrEhbr/yokoku/commit/74573f86d922d53e4bbcfd58a235af7cb5426697)) `+9619 / -7139 across 116 file(s)` - Aleksei Burmistrov
- **(web)** [**breaking**] serve the Dioxus app from the yokoku service - ([acc80c4](https://github.com/MrEhbr/yokoku/commit/acc80c42445cf595360c294c86b8fbb93094aded)) `+170 / -6 across 18 file(s)` - Aleksei Burmistrov
- **(web)** configure the web address with [web] host and port - ([390ec19](https://github.com/MrEhbr/yokoku/commit/390ec1931276b09d2b0f401177077dfb8eca6e95)) `+73 / -14 across 10 file(s)` - Aleksei Burmistrov
- **(web)** add the library page - ([069f5e5](https://github.com/MrEhbr/yokoku/commit/069f5e511cbd77e17dd03813330f773970cca8d0)) `+895 / -57 across 25 file(s)` - Aleksei Burmistrov
- **(web)** add series, movie, upcoming and missing pages - ([0b7c830](https://github.com/MrEhbr/yokoku/commit/0b7c830d3be5349245c10dd5ce342a1ef3cc4a7d)) `+2003 / -54 across 37 file(s)` - Aleksei Burmistrov
- **(web)** add the history page and item history on detail pages - ([138aa89](https://github.com/MrEhbr/yokoku/commit/138aa894d5c844dd8c44fc3be4fdd3267c9f75cd)) `+672 / -12 across 17 file(s)` - Aleksei Burmistrov
- **(web)** add the downloads page with live updates and import retry - ([01abab1](https://github.com/MrEhbr/yokoku/commit/01abab12c9065929c27c406d0dbadba96e496130)) `+842 / -37 across 21 file(s)` - Aleksei Burmistrov
- **(web)** add items from a search page - ([4aeaed5](https://github.com/MrEhbr/yokoku/commit/4aeaed50e68325aa744bba7b38fdc35494f9fc56)) `+1471 / -129 across 39 file(s)` - Aleksei Burmistrov
- **(web)** monitor items, seasons and episodes from their pages - ([68c9e42](https://github.com/MrEhbr/yokoku/commit/68c9e42b373ddcaefd798dfeda690f35ecad9fce)) `+303 / -48 across 11 file(s)` - Aleksei Burmistrov
- **(web)** refresh an item's metadata from its page - ([96bfef6](https://github.com/MrEhbr/yokoku/commit/96bfef61dd26f2c500949ab3ab00e951a9b9f516)) `+85 / -8 across 7 file(s)` - Aleksei Burmistrov
- **(web)** choose a series' numbering on its page - ([880cb20](https://github.com/MrEhbr/yokoku/commit/880cb20b24cbd8aac182a4a55561d280bc001173)) `+114 / -9 across 5 file(s)` - Aleksei Burmistrov
- **(web)** remove an item from its page, optionally with its files - ([fa494e0](https://github.com/MrEhbr/yokoku/commit/fa494e0ff9fc401536f2ae7571de7deaf59612ab)) `+148 / -3 across 8 file(s)` - Aleksei Burmistrov
- **(web)** delete an episode's or movie's file from its page - ([e51efa4](https://github.com/MrEhbr/yokoku/commit/e51efa4bc5478188267464856a759dfb2288a52d)) `+174 / -13 across 10 file(s)` - Aleksei Burmistrov
- **(web)** add torrents from the downloads and item pages - ([068dc73](https://github.com/MrEhbr/yokoku/commit/068dc7322757f921de33feb58c50129e01a1bea3)) `+355 / -18 across 10 file(s)` - Aleksei Burmistrov
- **(web)** preview and rename an item's files from its page - ([0ec6a50](https://github.com/MrEhbr/yokoku/commit/0ec6a505cbdcdb285c78b8fd6c98ff1c74a3636e)) `+430 / -16 across 15 file(s)` - Aleksei Burmistrov
- **(web)** add the settings page with root folders and connection tests - ([30ea5f9](https://github.com/MrEhbr/yokoku/commit/30ea5f98edc76b48b4af9fac4c1b57e54c82b6f9)) `+969 / -11 across 21 file(s)` - Aleksei Burmistrov
- **(web)** review and import unsure files from downloads and item pages - ([0529d34](https://github.com/MrEhbr/yokoku/commit/0529d3467d9d763f7dc4e910cbcffe718ce50868)) `+809 / -41 across 12 file(s)` - Aleksei Burmistrov
- **(web)** show an item's disk usage and the space its removal frees - ([3cd905b](https://github.com/MrEhbr/yokoku/commit/3cd905b81005b7b01ef85b0c6d64886026350aad)) `+52 / -15 across 5 file(s)` - Aleksei Burmistrov
- **(web)** fix the add torrent item on series and movie pages - ([30aeac6](https://github.com/MrEhbr/yokoku/commit/30aeac644b6b01074a03f82be8fa678a25276ad8)) `+62 / -30 across 3 file(s)` - Aleksei Burmistrov
- **(web)** search library items and episodes as you type - ([9c03f2e](https://github.com/MrEhbr/yokoku/commit/9c03f2ed753a6394ce071f0f0a39fcfad4252ddb)) `+182 / -37 across 8 file(s)` - Aleksei Burmistrov
- **(web)** replace the sidebar with a top bar and widen pages to 1920px - ([137bac8](https://github.com/MrEhbr/yokoku/commit/137bac84b4b31eb7481d39faeefd7b72a391566b)) `+53 / -70 across 3 file(s)` - Aleksei Burmistrov
- **(web)** add Wanted and Queue to the top bar with count badges - ([9f1cc41](https://github.com/MrEhbr/yokoku/commit/9f1cc4121607425482527c1314494304618096f5)) `+199 / -69 across 12 file(s)` - Aleksei Burmistrov
- **(web)** show the TMDB logo with the attribution notice - ([8c4015b](https://github.com/MrEhbr/yokoku/commit/8c4015bdd9629008f3342ca4cf6d2b275c3265aa)) `+6 / -0 across 2 file(s)` - Aleksei Burmistrov
- **(web)** scan the library on demand from Settings - ([c70addd](https://github.com/MrEhbr/yokoku/commit/c70addd0e5fa73d2a9600dd8d50d42bda7fcbdba)) `+96 / -8 across 7 file(s)` - Aleksei Burmistrov
- **(web)** show each reviewed file's new name (FR-4.11) - ([2590653](https://github.com/MrEhbr/yokoku/commit/2590653d1235b3cec9e66b6b74926428e379645a)) `+45 / -7 across 4 file(s)` - Aleksei Burmistrov
- **(web)** test a connection with the values as typed, saved or not - ([e7b4c71](https://github.com/MrEhbr/yokoku/commit/e7b4c71d9358dcfb57939d9001741c5e23b36d11)) `+135 / -39 across 10 file(s)` - Aleksei Burmistrov
- **(web)** choose the metadata language and region from lists - ([dfdfaf4](https://github.com/MrEhbr/yokoku/commit/dfdfaf4af46ff524b6845532bbdbbd208e21a266)) `+172 / -23 across 2 file(s)` - Aleksei Burmistrov
- **(web)** ask for a root folder while none exists - ([f62943c](https://github.com/MrEhbr/yokoku/commit/f62943c1352e87d606aa1928e18f4da7648d1415)) `+157 / -19 across 8 file(s)` - Aleksei Burmistrov
- **(web)** animate dialogs, hover cards, disclosures and loaded content - ([47b1caf](https://github.com/MrEhbr/yokoku/commit/47b1caf58c2296ab4dda3f193f95be2d672f927a)) `+126 / -55 across 17 file(s)` - Aleksei Burmistrov
- **(web)** choose which files to delete when removing or freeing space - ([6b22e61](https://github.com/MrEhbr/yokoku/commit/6b22e615224d36654c0b2163a5ca8890ccc6a9b2)) `+492 / -132 across 13 file(s)` - Aleksei Burmistrov
- add durable event log with ordered delivery - ([da4f758](https://github.com/MrEhbr/yokoku/commit/da4f758a694045ccbf262d574ec76301cde559ec)) `+2273 / -66 across 21 file(s)` - Aleksei Burmistrov
- add upcoming, calendar and missing views - ([55beeee](https://github.com/MrEhbr/yokoku/commit/55beeee99126fc19e53bd71e7c7f0882cf6dda52)) `+700 / -10 across 20 file(s)` - Aleksei Burmistrov
- import finished downloads - ([3ea694f](https://github.com/MrEhbr/yokoku/commit/3ea694f3fe7cb1a248c38b3872179feb91cba0dc)) `+282 / -48 across 15 file(s)` - Aleksei Burmistrov
- show history from the event log - ([7cfdf49](https://github.com/MrEhbr/yokoku/commit/7cfdf495dd3f2b72a9011ab6a2008132585700ba)) `+230 / -12 across 11 file(s)` - Aleksei Burmistrov
- trace use cases and log each state change they make - ([fa69140](https://github.com/MrEhbr/yokoku/commit/fa691400fab8aa6fd6d7d721df62338bd52c9d28)) `+109 / -36 across 16 file(s)` - Aleksei Burmistrov
- log each TMDB, Transmission, Jellyfin and ffprobe call at debug - ([afeb62c](https://github.com/MrEhbr/yokoku/commit/afeb62cd37667bb63995287c5585feb96566ebf2)) `+37 / -3 across 7 file(s)` - Aleksei Burmistrov
- refresh due metadata on a schedule - ([2b8623c](https://github.com/MrEhbr/yokoku/commit/2b8623ced5f0cb43603fb2b543a5a9a0c6afa3ed)) `+162 / -5 across 14 file(s)` - Aleksei Burmistrov
- run the service when yokoku is started without a command - ([58bde9f](https://github.com/MrEhbr/yokoku/commit/58bde9f8b26183ec1dcbeb8f258b057a658411e8)) `+196 / -108 across 14 file(s)` - Aleksei Burmistrov
- add interactivity patterns page to the gallery - ([f392846](https://github.com/MrEhbr/yokoku/commit/f39284672433a84c1bb5b2aae9fe80e81b86e6cd)) `+259 / -1 across 2 file(s)` - Aleksei Burmistrov
- add import review and live progress patterns to the gallery - ([b16f978](https://github.com/MrEhbr/yokoku/commit/b16f978f02318afea19443a7e351a2ceaf305775)) `+535 / -8 across 4 file(s)` - Aleksei Burmistrov
- keep dev data in data/ and default --config to config/app.toml - ([c584835](https://github.com/MrEhbr/yokoku/commit/c5848356d13710bf1f62a02037d57c453a655e54)) `+21 / -6 across 6 file(s)` - Aleksei Burmistrov
- download and cache item posters, backdrops and logos - ([a4981b5](https://github.com/MrEhbr/yokoku/commit/a4981b54cd88d714797ac72374eb0b14e4b5afef)) `+1087 / -128 across 53 file(s)` - Aleksei Burmistrov
- store item descriptions and episode overviews - ([9e6e424](https://github.com/MrEhbr/yokoku/commit/9e6e424d41d06fc532999e6b8fbf2f81cc674a61)) `+366 / -62 across 30 file(s)` - Aleksei Burmistrov
- announce download and import changes to watchers - ([1f2571d](https://github.com/MrEhbr/yokoku/commit/1f2571db5dca1cd468851afe79fa153544578b59)) `+204 / -30 across 16 file(s)` - Aleksei Burmistrov
- keep a reviewed file beside the one that holds its episode (FR-4.12) - ([0acb12b](https://github.com/MrEhbr/yokoku/commit/0acb12bccf840a930eb6a494bab48bd6ce06c48c)) `+213 / -18 across 7 file(s)` - Aleksei Burmistrov
- choose the season of a series torrent's files named without one - ([da1f810](https://github.com/MrEhbr/yokoku/commit/da1f810168f4b5e8c75acadc031e5f6c980418f1)) `+252 / -76 across 20 file(s)` - Aleksei Burmistrov
- bulk tools for the files selected in an import review - ([7ceee6c](https://github.com/MrEhbr/yokoku/commit/7ceee6c28e119b243dfabe506319f81614d4f9f8)) `+559 / -7 across 8 file(s)` - Aleksei Burmistrov

### Miscellaneous Chores

- **(bench)** profile the Prober with pprof under --profile-time - ([0181a82](https://github.com/MrEhbr/yokoku/commit/0181a829f3582d63009717b4ba31ad82f81670ef)) `+374 / -12 across 4 file(s)` - Aleksei Burmistrov
- **(cargo)** pack dev debuginfo to stop per-unit object litter - ([3abf10b](https://github.com/MrEhbr/yokoku/commit/3abf10bc05c545726eaf7dcb76a4ffd674b37061)) `+7 / -0 across 1 file(s)` - Aleksei Burmistrov
- **(cli)** drop the unused yokoku-detect dependency - ([d6b040a](https://github.com/MrEhbr/yokoku/commit/d6b040a2bd64739c4132e791ff70686b2ca8ab98)) `+0 / -2 across 2 file(s)` - Aleksei Burmistrov
- **(nix)** add transmission to the dev shell - ([7f56f15](https://github.com/MrEhbr/yokoku/commit/7f56f15f8f1e85afb2fad70e9098f2fd1b98ea9f)) `+1 / -0 across 1 file(s)` - Aleksei Burmistrov
- **(nix)** update flake inputs - ([c1956b7](https://github.com/MrEhbr/yokoku/commit/c1956b7ff376637265439d93e255d76ffaf20310)) `+14 / -14 across 1 file(s)` - Aleksei Burmistrov
- **(web)** vendor topcoat ui components - ([27be4ec](https://github.com/MrEhbr/yokoku/commit/27be4ecd0bcb613fd25b29cd3d51389445594324)) `+4756 / -27 across 39 file(s)` - Aleksei Burmistrov
- **(web)** move the web crate into the workspace - ([fd43ef2](https://github.com/MrEhbr/yokoku/commit/fd43ef287530cee5a8aca4a770fd637e57765c2e)) `+2194 / -4437 across 5 file(s)` - Aleksei Burmistrov
- set up workspace skeleton - ([f6eadfc](https://github.com/MrEhbr/yokoku/commit/f6eadfcdfa3e749f401f5407dcaeebb7a4c9f5a6)) `+738 / -454 across 47 file(s)` - Aleksei Burmistrov
- drop unused QUIET_TARGETS and unused dependencies - ([67c2e0a](https://github.com/MrEhbr/yokoku/commit/67c2e0a452a7e64d170bf7ee053151783ab5b5c0)) `+2 / -5 across 5 file(s)` - Aleksei Burmistrov
- ignore .envrc - ([407201b](https://github.com/MrEhbr/yokoku/commit/407201b4ee07bead76f71e66851ba95bd91814d7)) `+1 / -0 across 1 file(s)` - Aleksei Burmistrov
- add web recipes and topcoat CLI setup - ([242cf71](https://github.com/MrEhbr/yokoku/commit/242cf71de97db18acd74d4667386de9f0311a067)) `+24 / -9 across 2 file(s)` - Aleksei Burmistrov
- add `just web dev` and ignore the local database - ([1110524](https://github.com/MrEhbr/yokoku/commit/111052454430196cea074bde365de8f8a9d4978c)) `+9 / -1 across 3 file(s)` - Aleksei Burmistrov
- allow 'hel' test fragment in typos - ([ed2066a](https://github.com/MrEhbr/yokoku/commit/ed2066afb47983a82bac36f3e7b2f6939ee45769)) `+1 / -0 across 1 file(s)` - Aleksei Burmistrov
- dx fmt - ([52cd890](https://github.com/MrEhbr/yokoku/commit/52cd89038db76ccfbebf73990b2a8dd92ff24430)) `+233 / -88 across 24 file(s)` - Aleksei Burmistrov

### Performance

- **(media)** make library scans scale linearly - ([e702124](https://github.com/MrEhbr/yokoku/commit/e702124b5d914306206c828b4151e31d64263732)) `+105 / -30 across 4 file(s)` - Aleksei Burmistrov
- **(media)** read an item's files, details and folders once - ([31d8cc6](https://github.com/MrEhbr/yokoku/commit/31d8cc68431cc0a655ecb42a9e5995734c66017b)) `+161 / -39 across 7 file(s)` - Aleksei Burmistrov
- **(media)** look up subtitle language names in a cached map - ([65e1f2d](https://github.com/MrEhbr/yokoku/commit/65e1f2dff503c088bbc06eb201549cfde571de47)) `+33 / -3 across 3 file(s)` - Aleksei Burmistrov
- **(media)** read only the item's files when deleting - ([705b53f](https://github.com/MrEhbr/yokoku/commit/705b53f0ba285bb3f1615d2e71808e5df84bc15e)) `+3 / -2 across 1 file(s)` - Aleksei Burmistrov
- **(media)** read only the affected items' files for renames and reviews - ([c0346a8](https://github.com/MrEhbr/yokoku/commit/c0346a8650d02de01be87288fe0f586031a95d86)) `+20 / -12 across 2 file(s)` - Aleksei Burmistrov
- **(web)** render a disclosure's content from its first opening - ([3aec6de](https://github.com/MrEhbr/yokoku/commit/3aec6de72bd187114557620dd58b2a27122f0196)) `+12 / -4 across 2 file(s)` - Aleksei Burmistrov
- load the whole catalog in batched queries - ([70080a5](https://github.com/MrEhbr/yokoku/commit/70080a5762ea58aca0d86a67da8650d59721b37c)) `+107 / -23 across 6 file(s)` - Aleksei Burmistrov

### Refactoring

- **(app)** expose MetadataService as a field - ([0c77684](https://github.com/MrEhbr/yokoku/commit/0c77684d5ce0438a0f0b288e8cbd87d8261ded1a)) `+8 / -17 across 3 file(s)` - Aleksei Burmistrov
- **(app)** build the subscriptions from the App when delivery starts - ([d059481](https://github.com/MrEhbr/yokoku/commit/d059481f4c7f713b2234ba14544c9f015c35999a)) `+40 / -60 across 2 file(s)` - Aleksei Burmistrov
- **(app)** list the subscriptions with App::subscriptions - ([06efa9b](https://github.com/MrEhbr/yokoku/commit/06efa9bda23b6e6f1ad2511f65ed5441e57c6682)) `+34 / -33 across 2 file(s)` - Aleksei Burmistrov
- **(cli)** share the scanner and metadata sync - ([e76413d](https://github.com/MrEhbr/yokoku/commit/e76413d80833fbe134476caf192be00b0952dfa2)) `+5 / -5 across 1 file(s)` - Aleksei Burmistrov
- **(cli)** parse serve schedules in their config - ([224d53e](https://github.com/MrEhbr/yokoku/commit/224d53e44d82132bbe7a77e2cd9e1ede75dec343)) `+14 / -8 across 1 file(s)` - Aleksei Burmistrov
- **(cli)** flatten ItemArgs and share the episode/movie target check - ([3e2b7a2](https://github.com/MrEhbr/yokoku/commit/3e2b7a256c64cc4a6afbe58ea9c025e14b3309bf)) `+33 / -46 across 5 file(s)` - Aleksei Burmistrov
- **(cli)** print through output macros and a Paint trait - ([f7eef40](https://github.com/MrEhbr/yokoku/commit/f7eef40fd75ba2cbbcbc62677ca86b64972d2088)) `+336 / -411 across 28 file(s)` - Aleksei Burmistrov
- **(cli)** move command helpers onto the types they serve - ([bdc4300](https://github.com/MrEhbr/yokoku/commit/bdc4300d36d3eb03d1ca5895a7cc56faabc4657c)) `+65 / -154 across 9 file(s)` - Aleksei Burmistrov
- **(cli)** inline single-use print helpers - ([614cb2f](https://github.com/MrEhbr/yokoku/commit/614cb2f53336c7c7adf33603db7503bad2c6b927)) `+75 / -103 across 4 file(s)` - Aleksei Burmistrov
- **(cli)** drop the greet example and merge upcoming into calendar - ([2b4b005](https://github.com/MrEhbr/yokoku/commit/2b4b005c980589c0151a8cc0b0a15c44ec49491f)) `+104 / -117 across 12 file(s)` - Aleksei Burmistrov
- **(cli)** inline the remaining single-use print helpers - ([5e9dd7b](https://github.com/MrEhbr/yokoku/commit/5e9dd7b1b8a055dbf7112f4d1ac11dfd8899ee03)) `+87 / -102 across 3 file(s)` - Aleksei Burmistrov
- **(cli)** [**breaking**] nest TMDB settings under metadata.tmdb - ([b774b7f](https://github.com/MrEhbr/yokoku/commit/b774b7f438026b22245846e845c4fcac3a749c27)) `+37 / -29 across 5 file(s)` - Aleksei Burmistrov
- **(cli)** move the command-line interface into its own module - ([277f8ce](https://github.com/MrEhbr/yokoku/commit/277f8ce58f678311fbad6972fb7c920751ef0e10)) `+1937 / -1908 across 54 file(s)` - Aleksei Burmistrov
- **(cli)** name failed refresh items in the refresh command - ([0b55054](https://github.com/MrEhbr/yokoku/commit/0b55054c14d182f0df68d135d2facc7278f48af9)) `+10 / -15 across 2 file(s)` - Aleksei Burmistrov
- **(config)** [**breaking**] move configuration into yokoku-config - ([4dbf314](https://github.com/MrEhbr/yokoku/commit/4dbf314c4d8587ea18331f2b02afa853bc2dbf18)) `+752 / -683 across 70 file(s)` - Aleksei Burmistrov
- **(config)** make load a Config constructor - ([a1b7d0b](https://github.com/MrEhbr/yokoku/commit/a1b7d0b1abf3ffffe98d8950be976de66be80b21)) `+26 / -45 across 4 file(s)` - Aleksei Burmistrov
- **(config)** let config-rs nest the stored settings - ([ac9996e](https://github.com/MrEhbr/yokoku/commit/ac9996e9b801fe2cc8aca21b62152a806371d1a7)) `+12 / -31 across 2 file(s)` - Aleksei Burmistrov
- **(config)** return settings as display text - ([d514869](https://github.com/MrEhbr/yokoku/commit/d5148695a26a9bd9c5317853e343e01995084b94)) `+16 / -12 across 1 file(s)` - Aleksei Burmistrov
- **(config)** ask whether a key is secret instead of showing values - ([d85a9d5](https://github.com/MrEhbr/yokoku/commit/d85a9d551d90a5721ed15d178c0269f2a05a1423)) `+12 / -10 across 2 file(s)` - Aleksei Burmistrov
- **(config)** mask secrets by type instead of by key list - ([ebd3fad](https://github.com/MrEhbr/yokoku/commit/ebd3faddb1fd42193cd012c2fe086454b4ef6a56)) `+53 / -37 across 4 file(s)` - Aleksei Burmistrov
- **(config)** own the setting value and env override on Config - ([20daff7](https://github.com/MrEhbr/yokoku/commit/20daff7690bbe33b0bc40b1f6291338f376ad50b)) `+17 / -10 across 2 file(s)` - Aleksei Burmistrov
- **(config)** keep the web's settings ports in config/web.rs - ([ffd9b10](https://github.com/MrEhbr/yokoku/commit/ffd9b1014472d77bebb91cc80dc8278774b3fd90)) `+73 / -66 across 6 file(s)` - Aleksei Burmistrov
- **(core)** delete library files only by their ids - ([19326f5](https://github.com/MrEhbr/yokoku/commit/19326f57a3aa5b6d8ed934b2e8419f804a896034)) `+22 / -49 across 3 file(s)` - Aleksei Burmistrov
- **(db)** expose series and movie loaders inside the crate - ([72a5e5b](https://github.com/MrEhbr/yokoku/commit/72a5e5b87db349e430f482f23632f95470a339e1)) `+28 / -25 across 2 file(s)` - Aleksei Burmistrov
- **(db)** [**breaking**] squash migrations into one file per domain - ([d385580](https://github.com/MrEhbr/yokoku/commit/d3855800bd87df37e16d1d61accad1b8c0c25f6c)) `+126 / -167 across 16 file(s)` - Aleksei Burmistrov
- **(db)** decode columns through typed sqlx wrappers over free fns - ([aeeefd0](https://github.com/MrEhbr/yokoku/commit/aeeefd0830be9310c51fd59821ff1758e646d3ba)) `+476 / -444 across 16 file(s)` - Aleksei Burmistrov
- **(db)** claim revisions through Database::begin_save - ([83495f6](https://github.com/MrEhbr/yokoku/commit/83495f6ee17bf9e53dbaf5bf99b49b4eaefdc5dc)) `+30 / -36 across 5 file(s)` - Aleksei Burmistrov
- **(db)** bind event payloads through sqlx Json - ([69978eb](https://github.com/MrEhbr/yokoku/commit/69978ebe2f5842c0af1565b76b21c9bc2182f4cb)) `+1 / -4 across 2 file(s)` - Aleksei Burmistrov
- **(db)** save media changes through a Database method - ([42f2472](https://github.com/MrEhbr/yokoku/commit/42f247270d36757a0a1e9134afe889f9bebba05d)) `+63 / -78 across 1 file(s)` - Aleksei Burmistrov
- **(db)** stop appending events when a change commits - ([e110660](https://github.com/MrEhbr/yokoku/commit/e110660e963e3157412cba1ce31f28b4ecedf7a3)) `+26 / -39 across 9 file(s)` - Aleksei Burmistrov
- **(db)** open transactions from the pool directly - ([88d0afd](https://github.com/MrEhbr/yokoku/commit/88d0afda241db649f44b3ef0827d3f821d8f6deb)) `+6 / -10 across 6 file(s)` - Aleksei Burmistrov
- **(db)** bind file target columns at each statement - ([6d59ae0](https://github.com/MrEhbr/yokoku/commit/6d59ae033ad5f00d60506ccad4dc909c46309be8)) `+31 / -19 across 1 file(s)` - Aleksei Burmistrov
- **(db)** name storage modules after their tables - ([76daa22](https://github.com/MrEhbr/yokoku/commit/76daa2267057284155a59e26adac4a5adc7c1d2c)) `+1410 / -1413 across 17 file(s)` - Aleksei Burmistrov
- **(detect)** parse whole paths with one hunch call - ([43c26e8](https://github.com/MrEhbr/yokoku/commit/43c26e8c366861a6a1b36e71e25ccb7af1aa599a)) `+93 / -143 across 5 file(s)` - Aleksei Burmistrov
- **(detect)** classify files through methods on their types - ([9c9a525](https://github.com/MrEhbr/yokoku/commit/9c9a525fb5731eb0e8a5b0261c16296433ae6698)) `+104 / -99 across 6 file(s)` - Aleksei Burmistrov
- **(detect)** build import plans through methods on their types - ([77812da](https://github.com/MrEhbr/yokoku/commit/77812da71a9340ae63c9a8ef9948099cc9ede7dc)) `+200 / -203 across 7 file(s)` - Aleksei Burmistrov
- **(detect)** check word prefixes without allocating - ([b48ec30](https://github.com/MrEhbr/yokoku/commit/b48ec30cda566a1f0aa3ebe488cc117b776e49d4)) `+3 / -5 across 2 file(s)` - Aleksei Burmistrov
- **(domain)** move detect's MatchTarget to domain as FileTarget - ([1b494a7](https://github.com/MrEhbr/yokoku/commit/1b494a7aed504e64bb32fa387fd2e121e4e4761c)) `+28 / -23 across 6 file(s)` - Aleksei Burmistrov
- **(domain)** track the file id on episodes and movies - ([5985d6e](https://github.com/MrEhbr/yokoku/commit/5985d6ec36779af5d8f995f690ba1f2d7a67577b)) `+56 / -45 across 17 file(s)` - Aleksei Burmistrov
- **(domain)** move the Clock port to domain - ([9409879](https://github.com/MrEhbr/yokoku/commit/9409879f608deaaa9b16b58a68323d6713067f1c)) `+20 / -17 across 11 file(s)` - Aleksei Burmistrov
- **(domain)** move ItemId and MediaKind to domain - ([f54ffe3](https://github.com/MrEhbr/yokoku/commit/f54ffe3aecf33cfb287570ffd0e346b91985d84f)) `+59 / -57 across 20 file(s)` - Aleksei Burmistrov
- **(domain)** share one StorageError across all ports - ([1a74624](https://github.com/MrEhbr/yokoku/commit/1a746241e4ab5a938c4669f959115322c68b4605)) `+95 / -153 across 25 file(s)` - Aleksei Burmistrov
- **(domain)** merge FileTarget impl blocks - ([8e617dc](https://github.com/MrEhbr/yokoku/commit/8e617dc4e607ad30ac1f2015864d8ff17bfb1182)) `+0 / -2 across 1 file(s)` - Aleksei Burmistrov
- **(domain)** group the value types into fewer modules - ([ebc7201](https://github.com/MrEhbr/yokoku/commit/ebc7201f25d77971787ae6c7f3114154790ecc89)) `+534 / -556 across 23 file(s)` - Aleksei Burmistrov
- **(domain)** name items through ItemName - ([200d1cb](https://github.com/MrEhbr/yokoku/commit/200d1cbe03c735df3c70ef87d9f211d227329feb)) `+48 / -31 across 10 file(s)` - Aleksei Burmistrov
- **(domain)** construct series and movies with new - ([08c4d21](https://github.com/MrEhbr/yokoku/commit/08c4d2116b6f9630a2a0135b1c8c18790fb08c0d)) `+69 / -69 across 18 file(s)` - Aleksei Burmistrov
- **(domain)** inline has_aired into its two callers - ([95c97d2](https://github.com/MrEhbr/yokoku/commit/95c97d217fc03b114a9b0f1c9ca2aafa4c762130)) `+3 / -6 across 1 file(s)` - Aleksei Burmistrov
- **(domain)** build a span from episode refs with EpisodeSpan::from_refs - ([01059ce](https://github.com/MrEhbr/yokoku/commit/01059ce15d8af999d5c3fbe1fbc6c498f9099b43)) `+25 / -16 across 3 file(s)` - Aleksei Burmistrov
- **(downloads)** mark downloads removed through a Download method - ([2484915](https://github.com/MrEhbr/yokoku/commit/24849159b01756dd9fe020dc51ec6b26a6372752)) `+11 / -10 across 3 file(s)` - Aleksei Burmistrov
- **(downloads)** [**breaking**] publish download events after saving - ([25e2ee2](https://github.com/MrEhbr/yokoku/commit/25e2ee2da45982e15fbf67f16b67e4b9fcbd02f3)) `+53 / -30 across 9 file(s)` - Aleksei Burmistrov
- **(downloads)** remove the unused Downloads::test_connection - ([d73e7a5](https://github.com/MrEhbr/yokoku/commit/d73e7a52d9d2e18089b7f42cb12a9755731ea8c0)) `+0 / -7 across 2 file(s)` - Aleksei Burmistrov
- **(events)** dedupe event items with a HashSet - ([9adc728](https://github.com/MrEhbr/yokoku/commit/9adc72870bc3ee64dc747d92011fde7fc92dee52)) `+3 / -7 across 1 file(s)` - Aleksei Burmistrov
- **(events)** drop recycled from FileDeleted - ([14a1437](https://github.com/MrEhbr/yokoku/commit/14a143777378979822afe30d5269d2dd9a383678)) `+36 / -38 across 13 file(s)` - Aleksei Burmistrov
- **(events)** give each event its own struct - ([ea3db45](https://github.com/MrEhbr/yokoku/commit/ea3db45dab541c27fe17b269d26d39f034b72381)) `+469 / -343 across 37 file(s)` - Aleksei Burmistrov
- **(events)** handle each event type in its own Handler - ([b725210](https://github.com/MrEhbr/yokoku/commit/b725210480420c2ac0de91dc5d70388f45ace0e4)) `+321 / -185 across 20 file(s)` - Aleksei Burmistrov
- **(events)** make the event log concrete - ([83a9f38](https://github.com/MrEhbr/yokoku/commit/83a9f38e6fbf91cf018ef9dfdc940e592d518fe4)) `+462 / -518 across 30 file(s)` - Aleksei Burmistrov
- **(events)** deliver to subscriptions directly - ([df8b869](https://github.com/MrEhbr/yokoku/commit/df8b869d9321642228c972b5e162ae95693d033f)) `+42 / -70 across 8 file(s)` - Aleksei Burmistrov
- **(events)** remove Delivery::catch_up - ([2ea7766](https://github.com/MrEhbr/yokoku/commit/2ea77667e5d69807db10b0b76276d36dc058e854)) `+32 / -66 across 2 file(s)` - Aleksei Burmistrov
- **(events)** put the event log's storage behind EventStore - ([501d506](https://github.com/MrEhbr/yokoku/commit/501d5069bf0305202761fb2218319efaeac94c28)) `+250 / -182 across 23 file(s)` - Aleksei Burmistrov
- **(events)** import the event contract from yokoku-domain only - ([f0bfcbc](https://github.com/MrEhbr/yokoku/commit/f0bfcbcee182c836f334783c83ee2f8ecde8322a)) `+174 / -133 across 51 file(s)` - Aleksei Burmistrov
- **(fs)** build every FsError with FsError::new - ([46d83e8](https://github.com/MrEhbr/yokoku/commit/46d83e89a6c3fcf39be1dae1335f020b48212f73)) `+39 / -32 across 3 file(s)` - Aleksei Burmistrov
- **(jellyfin)** inline the unavailable error helper - ([0a9fe61](https://github.com/MrEhbr/yokoku/commit/0a9fe61a301669b13a9b4f92c3051a61a2e391ca)) `+3 / -7 across 1 file(s)` - Aleksei Burmistrov
- **(jellyfin)** read JSON answers through one get helper - ([e6eed27](https://github.com/MrEhbr/yokoku/commit/e6eed274df18486d849596542b546ac803011388)) `+7 / -3 across 1 file(s)` - Aleksei Burmistrov
- **(jobs)** run scheduled jobs on a tokio loop instead of apalis - ([c8467c2](https://github.com/MrEhbr/yokoku/commit/c8467c2c18af9500f9987411e2c467d1eee0ef82)) `+83 / -145 across 5 file(s)` - Aleksei Burmistrov
- **(jobs)** spawn the jobs from the App - ([d1fd4dd](https://github.com/MrEhbr/yokoku/commit/d1fd4ddfdcfbdb727b39fdfd32809502a99870b6)) `+10 / -40 across 2 file(s)` - Aleksei Burmistrov
- **(jobs)** parse cron schedules when the configuration loads - ([73d8b99](https://github.com/MrEhbr/yokoku/commit/73d8b996270925f4956285bd88ed1995edd166eb)) `+59 / -60 across 2 file(s)` - Aleksei Burmistrov
- **(jobs)** inline the metadata refresh job - ([2750a6c](https://github.com/MrEhbr/yokoku/commit/2750a6c83b108fbcba50174327da3c194f4f0b38)) `+7 / -11 across 1 file(s)` - Aleksei Burmistrov
- **(jobs)** run scheduled jobs from a Job enum - ([e5161a1](https://github.com/MrEhbr/yokoku/commit/e5161a13affe14370229f6be6bff089dc972b24b)) `+77 / -52 across 2 file(s)` - Aleksei Burmistrov
- **(jobs)** inline until into the tick loop - ([02e805d](https://github.com/MrEhbr/yokoku/commit/02e805df72f0949dc29e60641f6ee05711c76fe9)) `+3 / -6 across 1 file(s)` - Aleksei Burmistrov
- **(library)** extract catalog loading - ([00e60a6](https://github.com/MrEhbr/yokoku/commit/00e60a624007592f73dae70a4f955dc38427ea80)) `+33 / -7 across 3 file(s)` - Aleksei Burmistrov
- **(library)** cache lowercase sort keys and take LibraryFilter by value - ([30a00b2](https://github.com/MrEhbr/yokoku/commit/30a00b272071f42ab0e8c7bfd2f7eebf322432da)) `+3 / -3 across 2 file(s)` - Aleksei Burmistrov
- **(library)** compare titles case-insensitively without allocating - ([732c9d8](https://github.com/MrEhbr/yokoku/commit/732c9d8d8cd2cb6ba9856a80ee88991dcfc6dedb)) `+14 / -9 across 2 file(s)` - Aleksei Burmistrov
- **(library)** [**breaking**] publish library events after saving - ([01c58bd](https://github.com/MrEhbr/yokoku/commit/01c58bd7ac4d6093515fbca398138c3dcce2e644)) `+100 / -112 across 20 file(s)` - Aleksei Burmistrov
- **(library)** name new item folders with Naming directly - ([cadd1f0](https://github.com/MrEhbr/yokoku/commit/cadd1f0a71c8f37b3e829f7c89eb6974d4ac3f48)) `+29 / -52 across 5 file(s)` - Aleksei Burmistrov
- **(library)** drop LibrarySort's serde derives - ([a0f0957](https://github.com/MrEhbr/yokoku/commit/a0f0957aee541b6cd18ea251c669e0ff145c5791)) `+1 / -3 across 1 file(s)` - Aleksei Burmistrov
- **(media)** share subtitle discovery and cross-device moves - ([fe86027](https://github.com/MrEhbr/yokoku/commit/fe86027223eea32da424e010500c784d58e5aa00)) `+40 / -29 across 4 file(s)` - Aleksei Burmistrov
- **(media)** report import failures as MediaError - ([0b1995c](https://github.com/MrEhbr/yokoku/commit/0b1995c2a0605da1b9d72fc0644716e563a82c56)) `+51 / -35 across 3 file(s)` - Aleksei Burmistrov
- **(media)** define MediaFile::linked beside MediaFile - ([dd43be5](https://github.com/MrEhbr/yokoku/commit/dd43be597adddf8e159910f29754c30851d8c68b)) `+8 / -7 across 2 file(s)` - Aleksei Burmistrov
- **(media)** [**breaking**] publish media events after saving - ([5e73487](https://github.com/MrEhbr/yokoku/commit/5e7348757e9d99db914d0dfcb5ea917766ac1fc8)) `+105 / -79 across 16 file(s)` - Aleksei Burmistrov
- **(media)** return an import's destination as its item folder and name - ([1f6c8f4](https://github.com/MrEhbr/yokoku/commit/1f6c8f45a6c80081e47b72dcbf2fb37c69e0f599)) `+22 / -5 across 2 file(s)` - Aleksei Burmistrov
- **(media)** store how an import row settles a taken target as a resolution - ([00d7b0d](https://github.com/MrEhbr/yokoku/commit/00d7b0da829209268d3459f64c34795e14f1898c)) `+77 / -42 across 16 file(s)` - Aleksei Burmistrov
- **(media)** group the import pipeline under media::import - ([cc6461d](https://github.com/MrEhbr/yokoku/commit/cc6461dfafad6b4fadc1b42ea130b3fafb904d99)) `+868 / -863 across 8 file(s)` - Aleksei Burmistrov
- **(media)** move files across devices through FileSystem::move_file - ([277c607](https://github.com/MrEhbr/yokoku/commit/277c6076ef1b9e23841cff7860c88437938d9222)) `+13 / -14 across 3 file(s)` - Aleksei Burmistrov
- **(media)** split the sidecar subtitle lookup from the folder listing - ([dda78f1](https://github.com/MrEhbr/yokoku/commit/dda78f135b71db4badc85c2718654343c71bf209)) `+18 / -7 across 1 file(s)` - Aleksei Burmistrov
- **(media)** share the conversion of stored media info - ([e2d41e9](https://github.com/MrEhbr/yokoku/commit/e2d41e9f43f3758f89b3871d67a1ab10c7e883e1)) `+23 / -21 across 1 file(s)` - Aleksei Burmistrov
- **(metadata)** read releases and alternate titles through wire methods - ([bffe611](https://github.com/MrEhbr/yokoku/commit/bffe6114d03bab51b1cbbc7146fed702fce0ea9a)) `+43 / -36 across 2 file(s)` - Aleksei Burmistrov
- **(metadata)** inline the unavailable and invalid error helpers - ([e012a00](https://github.com/MrEhbr/yokoku/commit/e012a00be305d9eec2a4aad3d323232d9525f33d)) `+9 / -16 across 3 file(s)` - Aleksei Burmistrov
- **(metadata)** parse source dates while deserializing - ([7cff418](https://github.com/MrEhbr/yokoku/commit/7cff418fca0cc70a8120abaddcbe17e75c159f77)) `+48 / -35 across 7 file(s)` - Aleksei Burmistrov
- **(naming)** parse templates through a Builder - ([482a476](https://github.com/MrEhbr/yokoku/commit/482a476fcbd52e19b2cb1ce896a297a2b3cbeba7)) `+29 / -19 across 1 file(s)` - Aleksei Burmistrov
- **(naming)** render an item's title and year through Template - ([c24b53c](https://github.com/MrEhbr/yokoku/commit/c24b53cfe5fecbc4b7b53b8b35e9050b884f7b3b)) `+21 / -23 across 2 file(s)` - Aleksei Burmistrov
- **(nix)** build the flake with flake-parts - ([79de137](https://github.com/MrEhbr/yokoku/commit/79de13702558dead7f07e2596fcfdf20dc8b5c88)) `+87 / -45 across 2 file(s)` - Aleksei Burmistrov
- **(service)** stop the jobs, then the rest, through two tokens and JoinSets - ([0692776](https://github.com/MrEhbr/yokoku/commit/069277653f1ab98f4ae71c72abd2ce49d2033945)) `+27 / -32 across 3 file(s)` - Aleksei Burmistrov
- **(settings)** describe the Settings page's fields in the configuration - ([ac1a5b8](https://github.com/MrEhbr/yokoku/commit/ac1a5b81005fe28242e67260c8a8ad607a0e5fef)) `+421 / -334 across 11 file(s)` - Aleksei Burmistrov
- **(system)** convert ffprobe reports through From&lt;Report> for MediaInfo - ([ab29f6e](https://github.com/MrEhbr/yokoku/commit/ab29f6edf627c86f06256a0a3335e4ef2eb55b1d)) `+29 / -27 across 1 file(s)` - Aleksei Burmistrov
- **(system)** walk folders with walkdir - ([f85e3a3](https://github.com/MrEhbr/yokoku/commit/f85e3a334c6d670cd2dbcc825878d2ef2f4d4e11)) `+45 / -27 across 5 file(s)` - Aleksei Burmistrov
- **(test)** name the CLI test binary cli - ([cf5ab5d](https://github.com/MrEhbr/yokoku/commit/cf5ab5d9d05de420821d1d7c4fb2e1a92c7213f3)) `+61 / -61 across 2 file(s)` - Aleksei Burmistrov
- **(transmission)** convert wire torrents through From - ([ae24ef3](https://github.com/MrEhbr/yokoku/commit/ae24ef32f2851de62ab349c043f20b8c3c696e16)) `+32 / -28 across 1 file(s)` - Aleksei Burmistrov
- **(transmission)** inline the unavailable error helper - ([bac1bfd](https://github.com/MrEhbr/yokoku/commit/bac1bfd547bd16f4f4a33e72900a13c9930e320c)) `+3 / -6 across 1 file(s)` - Aleksei Burmistrov
- **(web)** nest topcoat primitives under components/ui - ([fcc0fa2](https://github.com/MrEhbr/yokoku/commit/fcc0fa2196dc178a5ef32a613e8086936e89f956)) `+4116 / -4118 across 86 file(s)` - Aleksei Burmistrov
- **(web)** flatten components/ui into components and move document_head into layout - ([59a046c](https://github.com/MrEhbr/yokoku/commit/59a046c5ce0089f1215b08bb0b86fe673e424e44)) `+3121 / -3128 across 97 file(s)` - Aleksei Burmistrov
- **(web)** move the library api into a folder - ([9dc2763](https://github.com/MrEhbr/yokoku/commit/9dc2763d78ab7d80aaa596306db4f5f5038aa383)) `+193 / -193 across 2 file(s)` - Aleksei Burmistrov
- **(web)** share the library error messages of server functions - ([33840f0](https://github.com/MrEhbr/yokoku/commit/33840f0b3c621b835a0c967614ccdd73a3f6ba12)) `+38 / -44 across 3 file(s)` - Aleksei Burmistrov
- **(web)** move the import review dialog into its own module folder - ([643e68c](https://github.com/MrEhbr/yokoku/commit/643e68c6f7653948af7565b7ad476fc05ec0103f)) `+476 / -476 across 2 file(s)` - Aleksei Burmistrov
- **(web)** pick the add torrent season with the shared season picker - ([0e82911](https://github.com/MrEhbr/yokoku/commit/0e8291126f1eed469fc32c5fec4dc9cdff3fff29)) `+11 / -41 across 2 file(s)` - Aleksei Burmistrov
- **(web)** wire AppState's dependencies from one table - ([867b5dd](https://github.com/MrEhbr/yokoku/commit/867b5dd907db209fe0d3a458a3599e6303c3f0dc)) `+28 / -100 across 1 file(s)` - Aleksei Burmistrov
- **(web)** share server error mapping and kind conversions - ([63d4741](https://github.com/MrEhbr/yokoku/commit/63d4741d563b51447a373e9cf283fa81c49e7be4)) `+65 / -73 across 6 file(s)` - Aleksei Burmistrov
- **(web)** default component event handlers to no-ops instead of options - ([31bab2b](https://github.com/MrEhbr/yokoku/commit/31bab2b70386a85dfe99d4f95d27a131b3449225)) `+101 / -128 across 5 file(s)` - Aleksei Burmistrov
- **(web)** share the popover placement classes of tooltip and hover card - ([fcb6ea2](https://github.com/MrEhbr/yokoku/commit/fcb6ea20603e45d6b67836c40b2d8aefe9e92966)) `+19 / -26 across 2 file(s)` - Aleksei Burmistrov
- **(web)** share the titled, closable dialog shell - ([600721a](https://github.com/MrEhbr/yokoku/commit/600721a654625e3f5215708305d4827c52f4cc12)) `+38 / -40 across 4 file(s)` - Aleksei Burmistrov
- **(web)** share the alert a page shows when its data fails to load - ([e85c7c7](https://github.com/MrEhbr/yokoku/commit/e85c7c7c1df1679afbf01440c9ecc87d6a9fbdb9)) `+27 / -39 across 8 file(s)` - Aleksei Burmistrov
- **(web)** write "N things" with one plural helper - ([9811347](https://github.com/MrEhbr/yokoku/commit/9811347c8ebf0bdfbc7cd9ad008a999f59763ea0)) `+35 / -32 across 5 file(s)` - Aleksei Burmistrov
- **(web)** follow live downloads only in the browser build - ([b67508b](https://github.com/MrEhbr/yokoku/commit/b67508b27ebec98a931563cafc6d5898d3f347f8)) `+22 / -26 across 1 file(s)` - Aleksei Burmistrov
- **(web)** borrow and move instead of cloning in pages and dialogs - ([34baa4b](https://github.com/MrEhbr/yokoku/commit/34baa4bfdf1794114110887f3f8afcaa3f673381)) `+39 / -53 across 10 file(s)` - Aleksei Burmistrov
- **(web)** tidy the gallery's import pattern and story props - ([77e1490](https://github.com/MrEhbr/yokoku/commit/77e1490da9868fb05ab2cc96d2877c2e50cb2cd7)) `+10 / -11 across 2 file(s)` - Aleksei Burmistrov
- **(web)** take small sidebar and sheet enums by value - ([1f9a024](https://github.com/MrEhbr/yokoku/commit/1f9a0240924023b348254bcc81e5d407d90aa6ab)) `+20 / -20 across 2 file(s)` - Aleksei Burmistrov
- **(web)** pull a setting's typed value and choice options out of its field - ([99b71f9](https://github.com/MrEhbr/yokoku/commit/99b71f90a418a081b052ae71e32a0b0f9c74ca63)) `+22 / -11 across 1 file(s)` - Aleksei Burmistrov
- **(web)** render a season's episodes in EpisodeTable - ([47eda12](https://github.com/MrEhbr/yokoku/commit/47eda1296dd8bfb144a0636f3d3894d53f732870)) `+107 / -92 across 1 file(s)` - Aleksei Burmistrov
- **(web)** delete files only through the remove dialog - ([6b4ab97](https://github.com/MrEhbr/yokoku/commit/6b4ab97ace25d18310f5d574cc99e4fceba279bd)) `+11 / -150 across 6 file(s)` - Aleksei Burmistrov
- **(yokoku)** build optional item args, numbering and log filters without repetition - ([a11f1bd](https://github.com/MrEhbr/yokoku/commit/a11f1bd68df5582d6eb6899949a64d57e09a1a8c)) `+30 / -29 across 7 file(s)` - Aleksei Burmistrov
-  [**breaking**]use UUIDv7 for domain ids - ([bc0dea1](https://github.com/MrEhbr/yokoku/commit/bc0dea101af19097a90860670bbbfa5a90106997)) `+56 / -16 across 8 file(s)` - Aleksei Burmistrov
- move SubtitleTags to domain - ([5c36a0f](https://github.com/MrEhbr/yokoku/commit/5c36a0f477f755ea6e223fff8c723fa9917c17da)) `+15 / -11 across 5 file(s)` - Aleksei Burmistrov
- use match for file and progress status branching - ([6eeadcc](https://github.com/MrEhbr/yokoku/commit/6eeadcc7e20b8acc2d596b38ec5ef5a186983cc1)) `+18 / -22 across 3 file(s)` - Aleksei Burmistrov
- move the event contract into domain - ([109531d](https://github.com/MrEhbr/yokoku/commit/109531de0be0dd82597e958ff951e84cb1aeed70)) `+544 / -547 across 9 file(s)` - Aleksei Burmistrov
-  [**breaking**]refresh metadata only on request - ([29eedcc](https://github.com/MrEhbr/yokoku/commit/29eedcc1447f36441dac2560125d5f54205bf72f)) `+2 / -32 across 8 file(s)` - Aleksei Burmistrov
- rename types whose names misled - ([d6c85c5](https://github.com/MrEhbr/yokoku/commit/d6c85c59677b6b7e120826db7bcae1436fd15449)) `+1014 / -994 across 65 file(s)` - Aleksei Burmistrov
- move title_with_year into the domain - ([4f1989c](https://github.com/MrEhbr/yokoku/commit/4f1989ccc05ae963aa1b5914298ed519358d0e36)) `+35 / -28 across 9 file(s)` - Aleksei Burmistrov
- rename modules after the ports and services they hold - ([a593466](https://github.com/MrEhbr/yokoku/commit/a5934664dcc6399788684f66acabbaab72609d2f)) `+378 / -378 across 18 file(s)` - Aleksei Burmistrov
- split episode spans out of domain series - ([ec52c20](https://github.com/MrEhbr/yokoku/commit/ec52c204464b64742c227d8ef8cf95a3e770f6da)) `+516 / -506 across 7 file(s)` - Aleksei Burmistrov
- move title and year choice into detect titles - ([aaed104](https://github.com/MrEhbr/yokoku/commit/aaed1044ed290c038b6edc8a8a88b20561fb794f)) `+71 / -69 across 2 file(s)` - Aleksei Burmistrov
- move renumber retargeting into media scan/renumber - ([d86a32b](https://github.com/MrEhbr/yokoku/commit/d86a32bb90fb957a945ac5381701179fdc5a30b7)) `+75 / -62 across 2 file(s)` - Aleksei Burmistrov
- give each db port impl its own file - ([cb40890](https://github.com/MrEhbr/yokoku/commit/cb4089031ce82ec0a43dced87f0f61b3651c62cc)) `+102 / -92 across 6 file(s)` - Aleksei Burmistrov
- move shared metadata date parsers into http - ([e958f48](https://github.com/MrEhbr/yokoku/commit/e958f4840917a0e138713e0580bb1d4489969537)) `+20 / -19 across 4 file(s)` - Aleksei Burmistrov
- rename transmission crate to download-clients - ([eae78d6](https://github.com/MrEhbr/yokoku/commit/eae78d691136b95acc44b225eb419aa6190327ed)) `+738 / -738 across 18 file(s)` - Aleksei Burmistrov
- extract media-servers crate from system - ([6a2762b](https://github.com/MrEhbr/yokoku/commit/6a2762b4859014937f563607abb6435ee8329948)) `+232 / -190 across 14 file(s)` - Aleksei Burmistrov
- move single-crate dependencies out of workspace root - ([085e0e5](https://github.com/MrEhbr/yokoku/commit/085e0e557d8926c39586e5f0f674822545e2d4d1)) `+26 / -52 across 12 file(s)` - Aleksei Burmistrov
- group crate dependencies by shared and local - ([adb6714](https://github.com/MrEhbr/yokoku/commit/adb6714b86982d1068f1c5639eb186a12c10f658)) `+29 / -17 across 10 file(s)` - Aleksei Burmistrov
- group path-only internal crates with local dependencies - ([7e5a190](https://github.com/MrEhbr/yokoku/commit/7e5a1900f34d8f9dfeef3eb5d011a8781ace570f)) `+2 / -2 across 1 file(s)` - Aleksei Burmistrov
- merge the adapter crates into yokoku-infra - ([c14927a](https://github.com/MrEhbr/yokoku/commit/c14927a5ef1b652597d5db64914ce296dd6b36b1)) `+12086 / -12247 across 190 file(s)` - Aleksei Burmistrov
- merge the feature crates into yokoku-core - ([e91cb85](https://github.com/MrEhbr/yokoku/commit/e91cb85b0e074602ca182b8f769e690522b656bb)) `+11538 / -11700 across 262 file(s)` - Aleksei Burmistrov
- fold yokoku-jobs and yokoku-config into the yokoku binary - ([6cc6195](https://github.com/MrEhbr/yokoku/commit/6cc6195689f673f47044878763e8dc9a44aeb0d3)) `+852 / -879 across 29 file(s)` - Aleksei Burmistrov
- split connection tests from the web's settings access - ([e633187](https://github.com/MrEhbr/yokoku/commit/e633187ca3d8fab30fa5e3e41b0f5951b71621cc)) `+82 / -84 across 10 file(s)` - Aleksei Burmistrov

### Tests

- **(config)** cover a bare section, the config file layer and the log settings - ([8288d85](https://github.com/MrEhbr/yokoku/commit/8288d85e2ffeb14d28e660c946c1d0f1082e0d6a)) `+30 / -0 across 2 file(s)` - Aleksei Burmistrov
- **(db)** cover bad stored values and string_enum round-trips - ([7341ad2](https://github.com/MrEhbr/yokoku/commit/7341ad27e8aea7e7f30db5f24d43bc9d1c9ffe97)) `+168 / -0 across 2 file(s)` - Aleksei Burmistrov
- **(db)** share fixtures and cover reading events backwards and rescan requests - ([aaaf4fc](https://github.com/MrEhbr/yokoku/commit/aaaf4fcf1f570bb278c79f5c76f42481af6fbc83)) `+127 / -77 across 7 file(s)` - Aleksei Burmistrov
- **(domain)** lock the settings event's format and cover spans, masking and subtitle tags - ([b6e91f9](https://github.com/MrEhbr/yokoku/commit/b6e91f95dfe0c1ff995e5b2adfef98fc2fc9b0d2)) `+77 / -0 across 4 file(s)` - Aleksei Burmistrov
- **(download-clients)** use the shared Transmission mock and cover a server error - ([83cb13c](https://github.com/MrEhbr/yokoku/commit/83cb13ca01c103bfcd8a80082b51bba3f76add31)) `+17 / -34 across 4 file(s)` - Aleksei Burmistrov
- **(downloads)** share the test clock and publisher, and cover two syncs taking on one torrent - ([a1c5e5f](https://github.com/MrEhbr/yokoku/commit/a1c5e5fe08c82418c80daf0df24e946a8fbfee5e)) `+20 / -22 across 3 file(s)` - Aleksei Burmistrov
- **(integrations)** use the shared test clock - ([cd459df](https://github.com/MrEhbr/yokoku/commit/cd459dfab2401fcd9452008d21696b51c9704575)) `+6 / -17 across 3 file(s)` - Aleksei Burmistrov
- **(jobs)** check the default schedules parse - ([e3770bf](https://github.com/MrEhbr/yokoku/commit/e3770bfe87996526c6217b5bc004fc54b8b25835)) `+6 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(library)** share test support, test listing and retries directly, and drop checks the domain owns - ([4fed132](https://github.com/MrEhbr/yokoku/commit/4fed13281c26ed08e75564bbbc618189a0a5d2c7)) `+153 / -120 across 8 file(s)` - Aleksei Burmistrov
- **(media)** merge App helper impls and simplify mocks - ([540e7a0](https://github.com/MrEhbr/yokoku/commit/540e7a04c33317a5f1bd1ddf1d88b4ca77e00a5d)) `+42 / -47 across 3 file(s)` - Aleksei Burmistrov
- **(media)** share test support and one linking helper, and cover movie removal and renumbering a gone series - ([51988ba](https://github.com/MrEhbr/yokoku/commit/51988bad4583650a93d30befd637ca474dbcaf45)) `+85 / -105 across 7 file(s)` - Aleksei Burmistrov
- **(media-servers)** use the shared Jellyfin mock - ([09b54eb](https://github.com/MrEhbr/yokoku/commit/09b54eba83d7707f7e261559219b83631d15efde)) `+5 / -9 across 3 file(s)` - Aleksei Burmistrov
- **(metadata)** share the TVDB login fixture and the recorded answers, and name errors on failure - ([c0ae25f](https://github.com/MrEhbr/yokoku/commit/c0ae25f5e1321f8d3934fbe2c88f26290576039d)) `+48 / -35 across 4 file(s)` - Aleksei Burmistrov
- **(metadata)** time out on a paused clock and stop endless TVDB pages after two - ([6e3510d](https://github.com/MrEhbr/yokoku/commit/6e3510dce0ca6c9a323de81354cd26bb76bfd98b)) `+39 / -22 across 4 file(s)` - Aleksei Burmistrov
- **(naming)** check any subtitle lands beside its video, named after it - ([21ec257](https://github.com/MrEhbr/yokoku/commit/21ec257396d351691fce1484e2d40b45a43e04c0)) `+20 / -0 across 1 file(s)` - Aleksei Burmistrov
- **(system)** check a push during a replay waits and is kept - ([8e82a28](https://github.com/MrEhbr/yokoku/commit/8e82a284db405b744dd6a5559ad66f0607ff16d3)) `+80 / -2 across 2 file(s)` - Aleksei Burmistrov
- **(system)** check the ffprobe report mapping without a process and share the in-memory event log - ([055fb57](https://github.com/MrEhbr/yokoku/commit/055fb57cef51b92d5c351b2cd21a51daeac61910)) `+71 / -81 across 5 file(s)` - Aleksei Burmistrov
- **(web)** cover a setting field's shown and saved values, its choices, and a rendered switch - ([52ea392](https://github.com/MrEhbr/yokoku/commit/52ea392bb7e0c64fc877e85697ff86c1a3c018df)) `+77 / -0 across 3 file(s)` - Aleksei Burmistrov
- **(yokoku)** keep one CLI test per wiring path, use the shared mocks, and cover movie roots and files - ([bfd3bbd](https://github.com/MrEhbr/yokoku/commit/bfd3bbd1650a4237d60cb0bd98a640e7709cf784)) `+51 / -102 across 6 file(s)` - Aleksei Burmistrov
- **(yokoku)** check a setting reload with a short event poll - ([ada6ef8](https://github.com/MrEhbr/yokoku/commit/ada6ef8169777861149e51070ff679c851b34f2c)) `+1 / -0 across 1 file(s)` - Aleksei Burmistrov
- benchmark library listing and scanning - ([0ef5bf9](https://github.com/MrEhbr/yokoku/commit/0ef5bf9f63d6eed886d5154439df2b6b51d74e94)) `+168 / -10 across 1 file(s)` - Aleksei Burmistrov
- isolate metadata CLI tests from the shell's TVDB key - ([53d631d](https://github.com/MrEhbr/yokoku/commit/53d631d0112500030665a877d1889306f2ce6055)) `+2 / -1 across 1 file(s)` - Aleksei Burmistrov
- cover Transmission connection testing and scheduled jobs through the web API - ([544b666](https://github.com/MrEhbr/yokoku/commit/544b666173e5131f546d5600e23860ed109eaf1d)) `+77 / -1 across 1 file(s)` - Aleksei Burmistrov
- add a shared test-support crate - ([39608ef](https://github.com/MrEhbr/yokoku/commit/39608eff47a63898ab26f0f21aa5f8a9a4a01b4a)) `+294 / -74 across 11 file(s)` - Aleksei Burmistrov
- keep proptest regressions where multi-file test binaries look - ([8981395](https://github.com/MrEhbr/yokoku/commit/8981395eb5a52a3c61182794964e8a7932c14f02)) `+22 / -22 across 6 file(s)` - Aleksei Burmistrov

### Build

- **(web)** commit the generated stylesheet - ([5e4475d](https://github.com/MrEhbr/yokoku/commit/5e4475d2f9e492bc14108977faad138076c255a1)) `+3608 / -16 across 5 file(s)` - Aleksei Burmistrov
- pin the Rust toolchain in rust-toolchain.toml - ([df638c7](https://github.com/MrEhbr/yokoku/commit/df638c78f5a5813ec4d463ae5196b19a1ef1631d)) `+21 / -18 across 3 file(s)` - Aleksei Burmistrov

### Statistics

- 392 commit(s) contributed to the release.
- 6 day(s) between first and last commit.
- 392 commit(s) parsed as conventional.
- Diff totals: +131003 / -72898 across 3986 file change(s) (sum across commits, may double-count files touched in multiple commits).


