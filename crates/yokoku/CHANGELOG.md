# Changelog

All notable changes to this project will be documented in this file. See [conventional commits](https://www.conventionalcommits.org/) for commit guidelines.

---
## [0.14.0](https://github.com/MrEhbr/yokoku/compare/v0.13.0..v0.14.0) - 2026-12-09

### Features

- **(notifications)** send Telegram notifications to a group topic - ([59e3135](https://github.com/MrEhbr/yokoku/commit/59e3135d0e93b565b9785d37d4e43fe537228bdc)) `+43 / -2 across 7 file(s)` - Aleksei Burmistrov

### Statistics

- 1 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 1 commit(s) parsed as conventional.
- Diff totals: +43 / -2 across 7 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 5 day(s) since the previous release.

## [0.13.0](https://github.com/MrEhbr/yokoku/compare/v0.12.0..v0.13.0) - 2026-12-04

### Bug Fixes

- **(downloads)** track a torrent added again after it left the client - ([edad4cc](https://github.com/MrEhbr/yokoku/commit/edad4cc740885f83e5a292d28354014115c46ad5)) `+206 / -95 across 14 file(s)` - Aleksei Burmistrov

### Features

- **(notifications)** send rich notifications to Telegram and ntfy - ([ced4259](https://github.com/MrEhbr/yokoku/commit/ced425955bc848a73837f13c6f65e3dfdbf83cf9)) `+1198 / -179 across 24 file(s)` - Aleksei Burmistrov
- **(rich-notifications/01-01)** build notifications from library data - ([8d03940](https://github.com/MrEhbr/yokoku/commit/8d03940d98ed5d5a87a18d5fcbff0c813395a11f)) `+700 / -231 across 23 file(s)` - Aleksei Burmistrov

### Statistics

- 3 commit(s) contributed to the release.
- 14 day(s) between first and last commit.
- 3 commit(s) parsed as conventional.
- Diff totals: +2104 / -505 across 61 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 23 day(s) since the previous release.

## [0.12.0](https://github.com/MrEhbr/yokoku/compare/v0.11.0..v0.12.0) - 2026-11-11

### Features

- **(notifications)** add Telegram as an alternative notification service - ([05d251d](https://github.com/MrEhbr/yokoku/commit/05d251df56d98893e330dc97de09311f87a0039a)) `+454 / -23 across 18 file(s)` - Aleksei Burmistrov

### Statistics

- 1 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 1 commit(s) parsed as conventional.
- Diff totals: +454 / -23 across 18 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 18 day(s) since the previous release.

## [0.11.0](https://github.com/MrEhbr/yokoku/compare/v0.10.0..v0.11.0) - 2026-10-24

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

### Statistics

- 9 commit(s) contributed to the release.
- 1 day(s) between first and last commit.
- 9 commit(s) parsed as conventional.
- Diff totals: +2808 / -1707 across 137 file change(s) (sum across commits, may double-count files touched in multiple commits).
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

### Features

- **(web)** scan the item's folder on refresh - ([8520bbc](https://github.com/MrEhbr/yokoku/commit/8520bbca0cfecbdd2e130b7994ea5db7852fb293)) `+20 / -7 across 3 file(s)` - Aleksei Burmistrov
- **(web)** show the series folder on its page - ([0c06048](https://github.com/MrEhbr/yokoku/commit/0c0604857364a0aa4a3e988ed71855cc4aa8c4b5)) `+17 / -4 across 3 file(s)` - Aleksei Burmistrov

### Statistics

- 2 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 2 commit(s) parsed as conventional.
- Diff totals: +37 / -11 across 6 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 4 day(s) since the previous release.

## [0.8.0](https://github.com/MrEhbr/yokoku/compare/v0.7.0..v0.8.0) - 2026-10-07

### Features

- show IMDb ratings on series and movie pages - ([6c8d881](https://github.com/MrEhbr/yokoku/commit/6c8d88126a7b80540739513bed590e47aa3d3c1d)) `+1257 / -86 across 67 file(s)` - Aleksei Burmistrov
- add a completions command and install completions in the Nix package - ([1234eb8](https://github.com/MrEhbr/yokoku/commit/1234eb8994a4238a1f9fdb3ee6a5205ad2c4720d)) `+70 / -1 across 11 file(s)` - Aleksei Burmistrov

### Refactoring

- derive the job list and names from clap - ([78f1d6d](https://github.com/MrEhbr/yokoku/commit/78f1d6df01c852efcee968b7e29891f098273a29)) `+7 / -34 across 1 file(s)` - Aleksei Burmistrov

### Statistics

- 3 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 3 commit(s) parsed as conventional.
- Diff totals: +1334 / -121 across 79 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 2 day(s) since the previous release.

## [0.7.0](https://github.com/MrEhbr/yokoku/compare/v0.6.0..v0.7.0) - 2026-10-05

### Features

- search releases through Jackett - ([aac4ffc](https://github.com/MrEhbr/yokoku/commit/aac4ffc48e902beffbf56d9efa2fbc51eba202c3)) `+1731 / -41 across 41 file(s)` - Aleksei Burmistrov

### Statistics

- 1 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 1 commit(s) parsed as conventional.
- Diff totals: +1731 / -41 across 41 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 1 day(s) since the previous release.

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

### Features

- **(cli)** run any scheduled job once with yokoku job - ([34bb48c](https://github.com/MrEhbr/yokoku/commit/34bb48c9818f4d537d451c40f080010efeec770a)) `+86 / -5 across 9 file(s)` - Aleksei Burmistrov

### Statistics

- 1 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 1 commit(s) parsed as conventional.
- Diff totals: +86 / -5 across 9 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 1 day(s) since the previous release.

## [0.3.0](https://github.com/MrEhbr/yokoku/compare/v0.2.0..v0.3.0) - 2026-10-03

### Bug Fixes

- **(jobs)** run schedules in the configured time zone - ([e344be6](https://github.com/MrEhbr/yokoku/commit/e344be658e1f39a3b23c792bd4961a39f9d2e046)) `+29 / -8 across 3 file(s)` - Aleksei Burmistrov

### Features

- **(library)** read root folders from the config file and name them - ([2160e59](https://github.com/MrEhbr/yokoku/commit/2160e598c49cd96b869a615f97f24a54828738eb)) `+542 / -136 across 35 file(s)` - Aleksei Burmistrov

### Miscellaneous Chores

- cut rationale and fix stale comments - ([d28ece7](https://github.com/MrEhbr/yokoku/commit/d28ece784d5e4156e04d259a06ca549dd6984a92)) `+73 / -101 across 52 file(s)` - Aleksei Burmistrov

### Statistics

- 3 commit(s) contributed to the release.
- 1 day(s) between first and last commit.
- 3 commit(s) parsed as conventional.
- Diff totals: +644 / -245 across 90 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 1 day(s) since the previous release.

## [0.2.0](https://github.com/MrEhbr/yokoku/compare/v0.1.0..v0.2.0) - 2026-10-02

### Documentation

- describe yokoku in the CLI help and README - ([4addb34](https://github.com/MrEhbr/yokoku/commit/4addb34358e333b5f4ee607338fd3d280c34ba37)) `+2 / -2 across 2 file(s)` - Aleksei Burmistrov

### Features

- **(config)** [**breaking**] read environment variables with the YOKOKU__ prefix - ([21711dd](https://github.com/MrEhbr/yokoku/commit/21711ddad3d9b764d9416d9bd6d06ea11f7742ce)) `+70 / -69 across 17 file(s)` - Aleksei Burmistrov

### Build

- **(release)** ship static musl binaries with mimalloc - ([38d2bd4](https://github.com/MrEhbr/yokoku/commit/38d2bd4048c7b9385c0da6094a2539be64efbc9c)) `+28 / -2 across 4 file(s)` - Aleksei Burmistrov

### Statistics

- 3 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 3 commit(s) parsed as conventional.
- Diff totals: +100 / -73 across 23 file change(s) (sum across commits, may double-count files touched in multiple commits).

## [0.1.0] - 2026-10-02

### Bug Fixes

- **(cli)** exit quietly when stdout is closed - ([fc5ecd9](https://github.com/MrEhbr/yokoku/commit/fc5ecd962bc20fdbfe9b9ec5f2cbbf9334841a69)) `+95 / -45 across 11 file(s)` - Aleksei Burmistrov
- **(cli)** keep sqlx, reqwest and apalis quiet below warn by default - ([f44689c](https://github.com/MrEhbr/yokoku/commit/f44689c5729e8228861fc0f3e7973136b3171269)) `+1 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(events)** retry deliveries that were given up on - ([c64716e](https://github.com/MrEhbr/yokoku/commit/c64716ef700d161c97853f27c5a58d969640ea5d)) `+187 / -8 across 8 file(s)` - Aleksei Burmistrov
- **(library)** link files where media holds them now - ([7869e9e](https://github.com/MrEhbr/yokoku/commit/7869e9ecf9f58ec5a9110b051d6b50a44808018f)) `+134 / -27 across 7 file(s)` - Aleksei Burmistrov
- **(media)** requeue interrupted imports under the library lock - ([ddfbb70](https://github.com/MrEhbr/yokoku/commit/ddfbb70b45b15d316a52e4cecb9a63ed4f0e6fb6)) `+52 / -14 across 5 file(s)` - Aleksei Burmistrov
- **(test)** run a service test's scheduled jobs only when it asks - ([313c0b2](https://github.com/MrEhbr/yokoku/commit/313c0b2ca92449f05920349c1735f1c63fd60870)) `+16 / -1 across 1 file(s)` - Aleksei Burmistrov
- **(web)** list an item's files by episode number - ([63af8e9](https://github.com/MrEhbr/yokoku/commit/63af8e961f264882b2b64779d2f791f317ddcca4)) `+31 / -6 across 2 file(s)` - Aleksei Burmistrov
- stop concurrent saves from undoing each other - ([72d85e4](https://github.com/MrEhbr/yokoku/commit/72d85e407706c908a443abd0c6b9b5b47ad77a51)) `+337 / -115 across 30 file(s)` - Aleksei Burmistrov
- move file targets with renumbered episodes - ([1c7eb07](https://github.com/MrEhbr/yokoku/commit/1c7eb070c5013d875f3ddaf01950b2a75ec38434)) `+291 / -29 across 12 file(s)` - Aleksei Burmistrov

### Documentation

- attribute TMDB and TheTVDB - ([fb6940c](https://github.com/MrEhbr/yokoku/commit/fb6940cc31fcc90af7316da14d4ddcf980c8baf5)) `+17 / -1 across 3 file(s)` - Aleksei Burmistrov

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
- **(db)** store alternate titles of series and movies - ([d48bacf](https://github.com/MrEhbr/yokoku/commit/d48bacfd36e1e86b7ffdeefa477386eaca3ed4b4)) `+72 / -19 across 19 file(s)` - Aleksei Burmistrov
- **(downloads)** record when a download's files reach the library - ([1f99170](https://github.com/MrEhbr/yokoku/commit/1f99170ff64b842e38723af48f18a4f653dd324c)) `+84 / -13 across 8 file(s)` - Aleksei Burmistrov
- **(downloads)** remove imported torrents once seeding is finished - ([9794855](https://github.com/MrEhbr/yokoku/commit/97948558c2338c72b3d1674b2896babe5bb99cfb)) `+185 / -25 across 14 file(s)` - Aleksei Burmistrov
- **(downloads)** pick up torrents added directly in Transmission - ([4ab7327](https://github.com/MrEhbr/yokoku/commit/4ab7327d841bfaacd26a2e6a79a6ce72e7d495ab)) `+204 / -30 across 8 file(s)` - Aleksei Burmistrov
- **(events)** spool events the log refuses and replay them - ([46f6fc6](https://github.com/MrEhbr/yokoku/commit/46f6fc66fd857991f3dab56fbd3f0348cda9be7f)) `+459 / -56 across 18 file(s)` - Aleksei Burmistrov
- **(events)** follow a command through its events with a correlation id - ([9060d05](https://github.com/MrEhbr/yokoku/commit/9060d054679ddf1bae3121be2b6fb068862a2d16)) `+331 / -123 across 26 file(s)` - Aleksei Burmistrov
- **(events)** keep refused events in memory - ([dcfff45](https://github.com/MrEhbr/yokoku/commit/dcfff45f63993d364638b617ba962b25da70f147)) `+177 / -507 across 27 file(s)` - Aleksei Burmistrov
- **(integrations)** sync watched files from the Jellyfin user's played items - ([92e7573](https://github.com/MrEhbr/yokoku/commit/92e75734adcc561019e8cada7c63ebf6e57e9e72)) `+760 / -16 across 20 file(s)` - Aleksei Burmistrov
- **(jobs)** refresh metadata and scan root folders on a schedule - ([49a2f3a](https://github.com/MrEhbr/yokoku/commit/49a2f3ae73bdf5d8a84d196c87f4423c0b16694d)) `+62 / -14 across 7 file(s)` - Aleksei Burmistrov
- **(jobs)** apply a changed schedule while the service runs - ([846275c](https://github.com/MrEhbr/yokoku/commit/846275c1fe0c3bb2db9f4b0f5d9edbb3245b52db)) `+93 / -50 across 6 file(s)` - Aleksei Burmistrov
- **(library)** show and filter by watched state - ([854bf73](https://github.com/MrEhbr/yokoku/commit/854bf73a852d96cab8d01580cd41ca331821983d)) `+351 / -60 across 17 file(s)` - Aleksei Burmistrov
- **(media)** track where imports come from and how far they got - ([48aa087](https://github.com/MrEhbr/yokoku/commit/48aa0873fbd62dd66a20a3706fab4ba6cf9c9316)) `+337 / -41 across 11 file(s)` - Aleksei Burmistrov
- **(media)** hold the library lock while files change - ([beccfef](https://github.com/MrEhbr/yokoku/commit/beccfefa680bf7119a49ade07980f49acd1a0988)) `+109 / -20 across 8 file(s)` - Aleksei Burmistrov
- **(media)** [**breaking**] give every item a root and a fixed folder, scan only item folders - ([8b96148](https://github.com/MrEhbr/yokoku/commit/8b96148dce10a0e99b20a7bea94772a5748a0ba8)) `+944 / -398 across 47 file(s)` - Aleksei Burmistrov
- **(media)** [**breaking**] remove the recycle folder - ([7ee6a88](https://github.com/MrEhbr/yokoku/commit/7ee6a8844a5e573c27a68cab0e139a5526947b04)) `+46 / -310 across 23 file(s)` - Aleksei Burmistrov
- **(media,detect)** describe skip reasons and review conflicts through Display - ([010bda7](https://github.com/MrEhbr/yokoku/commit/010bda7d5f3223c684e001497a4f4636b32dff0c)) `+21 / -116 across 4 file(s)` - Aleksei Burmistrov
- **(metadata)** fetch alternate titles from TMDB - ([c86dd37](https://github.com/MrEhbr/yokoku/commit/c86dd37a0fdb43e720587a112026849b28a8a090)) `+344 / -23 across 8 file(s)` - Aleksei Burmistrov
- **(metadata)** add TheTVDB as an optional series source - ([b1fc67d](https://github.com/MrEhbr/yokoku/commit/b1fc67d4b97591f7e5c8039b6b5e4e2e9b8f20fc)) `+757 / -10 across 16 file(s)` - Aleksei Burmistrov
- **(review)** match imports in a table that keeps partial matches - ([cc29a06](https://github.com/MrEhbr/yokoku/commit/cc29a068f167dbfe4ec9c8b7114c0ce36881291c)) `+1397 / -663 across 25 file(s)` - Aleksei Burmistrov
- **(settings)** reload a running service when settings change - ([bee7e67](https://github.com/MrEhbr/yokoku/commit/bee7e676f4159cabb92c1203d108bbc28f43a085)) `+95 / -9 across 10 file(s)` - Aleksei Burmistrov
- **(settings)** show every setting, read-only when it needs a restart - ([d8c1dfe](https://github.com/MrEhbr/yokoku/commit/d8c1dfe23becfaadb5e93c84c97ce7ecd0896aed)) `+343 / -88 across 19 file(s)` - Aleksei Burmistrov
- **(transmission)** list all torrents, report finished seeding and remove torrents - ([b1d4718](https://github.com/MrEhbr/yokoku/commit/b1d4718021ac2d1699941d53a7c71d32ad201e6f)) `+118 / -3 across 7 file(s)` - Aleksei Burmistrov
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
- **(web)** add Wanted and Queue to the top bar with count badges - ([9f1cc41](https://github.com/MrEhbr/yokoku/commit/9f1cc4121607425482527c1314494304618096f5)) `+199 / -69 across 12 file(s)` - Aleksei Burmistrov
- **(web)** scan the library on demand from Settings - ([c70addd](https://github.com/MrEhbr/yokoku/commit/c70addd0e5fa73d2a9600dd8d50d42bda7fcbdba)) `+96 / -8 across 7 file(s)` - Aleksei Burmistrov
- **(web)** show each reviewed file's new name (FR-4.11) - ([2590653](https://github.com/MrEhbr/yokoku/commit/2590653d1235b3cec9e66b6b74926428e379645a)) `+45 / -7 across 4 file(s)` - Aleksei Burmistrov
- **(web)** test a connection with the values as typed, saved or not - ([e7b4c71](https://github.com/MrEhbr/yokoku/commit/e7b4c71d9358dcfb57939d9001741c5e23b36d11)) `+135 / -39 across 10 file(s)` - Aleksei Burmistrov
- **(web)** choose which files to delete when removing or freeing space - ([6b22e61](https://github.com/MrEhbr/yokoku/commit/6b22e615224d36654c0b2163a5ca8890ccc6a9b2)) `+492 / -132 across 13 file(s)` - Aleksei Burmistrov
- add upcoming, calendar and missing views - ([55beeee](https://github.com/MrEhbr/yokoku/commit/55beeee99126fc19e53bd71e7c7f0882cf6dda52)) `+700 / -10 across 20 file(s)` - Aleksei Burmistrov
- import finished downloads - ([3ea694f](https://github.com/MrEhbr/yokoku/commit/3ea694f3fe7cb1a248c38b3872179feb91cba0dc)) `+282 / -48 across 15 file(s)` - Aleksei Burmistrov
- show history from the event log - ([7cfdf49](https://github.com/MrEhbr/yokoku/commit/7cfdf495dd3f2b72a9011ab6a2008132585700ba)) `+230 / -12 across 11 file(s)` - Aleksei Burmistrov
- refresh due metadata on a schedule - ([2b8623c](https://github.com/MrEhbr/yokoku/commit/2b8623ced5f0cb43603fb2b543a5a9a0c6afa3ed)) `+162 / -5 across 14 file(s)` - Aleksei Burmistrov
- run the service when yokoku is started without a command - ([58bde9f](https://github.com/MrEhbr/yokoku/commit/58bde9f8b26183ec1dcbeb8f258b057a658411e8)) `+196 / -108 across 14 file(s)` - Aleksei Burmistrov
- keep dev data in data/ and default --config to config/app.toml - ([c584835](https://github.com/MrEhbr/yokoku/commit/c5848356d13710bf1f62a02037d57c453a655e54)) `+21 / -6 across 6 file(s)` - Aleksei Burmistrov
- download and cache item posters, backdrops and logos - ([a4981b5](https://github.com/MrEhbr/yokoku/commit/a4981b54cd88d714797ac72374eb0b14e4b5afef)) `+1087 / -128 across 53 file(s)` - Aleksei Burmistrov
- store item descriptions and episode overviews - ([9e6e424](https://github.com/MrEhbr/yokoku/commit/9e6e424d41d06fc532999e6b8fbf2f81cc674a61)) `+366 / -62 across 30 file(s)` - Aleksei Burmistrov
- announce download and import changes to watchers - ([1f2571d](https://github.com/MrEhbr/yokoku/commit/1f2571db5dca1cd468851afe79fa153544578b59)) `+204 / -30 across 16 file(s)` - Aleksei Burmistrov
- choose the season of a series torrent's files named without one - ([da1f810](https://github.com/MrEhbr/yokoku/commit/da1f810168f4b5e8c75acadc031e5f6c980418f1)) `+252 / -76 across 20 file(s)` - Aleksei Burmistrov

### Miscellaneous Chores

- **(bench)** profile the Prober with pprof under --profile-time - ([0181a82](https://github.com/MrEhbr/yokoku/commit/0181a829f3582d63009717b4ba31ad82f81670ef)) `+374 / -12 across 4 file(s)` - Aleksei Burmistrov
- **(cli)** drop the unused yokoku-detect dependency - ([d6b040a](https://github.com/MrEhbr/yokoku/commit/d6b040a2bd64739c4132e791ff70686b2ca8ab98)) `+0 / -2 across 2 file(s)` - Aleksei Burmistrov
- set up workspace skeleton - ([f6eadfc](https://github.com/MrEhbr/yokoku/commit/f6eadfcdfa3e749f401f5407dcaeebb7a4c9f5a6)) `+738 / -454 across 47 file(s)` - Aleksei Burmistrov
- drop unused QUIET_TARGETS and unused dependencies - ([67c2e0a](https://github.com/MrEhbr/yokoku/commit/67c2e0a452a7e64d170bf7ee053151783ab5b5c0)) `+2 / -5 across 5 file(s)` - Aleksei Burmistrov

### Performance

- **(web)** render a disclosure's content from its first opening - ([3aec6de](https://github.com/MrEhbr/yokoku/commit/3aec6de72bd187114557620dd58b2a27122f0196)) `+12 / -4 across 2 file(s)` - Aleksei Burmistrov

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
- **(config)** ask whether a key is secret instead of showing values - ([d85a9d5](https://github.com/MrEhbr/yokoku/commit/d85a9d551d90a5721ed15d178c0269f2a05a1423)) `+12 / -10 across 2 file(s)` - Aleksei Burmistrov
- **(config)** mask secrets by type instead of by key list - ([ebd3fad](https://github.com/MrEhbr/yokoku/commit/ebd3faddb1fd42193cd012c2fe086454b4ef6a56)) `+53 / -37 across 4 file(s)` - Aleksei Burmistrov
- **(config)** own the setting value and env override on Config - ([20daff7](https://github.com/MrEhbr/yokoku/commit/20daff7690bbe33b0bc40b1f6291338f376ad50b)) `+17 / -10 across 2 file(s)` - Aleksei Burmistrov
- **(config)** keep the web's settings ports in config/web.rs - ([ffd9b10](https://github.com/MrEhbr/yokoku/commit/ffd9b1014472d77bebb91cc80dc8278774b3fd90)) `+73 / -66 across 6 file(s)` - Aleksei Burmistrov
- **(domain)** move ItemId and MediaKind to domain - ([f54ffe3](https://github.com/MrEhbr/yokoku/commit/f54ffe3aecf33cfb287570ffd0e346b91985d84f)) `+59 / -57 across 20 file(s)` - Aleksei Burmistrov
- **(domain)** name items through ItemName - ([200d1cb](https://github.com/MrEhbr/yokoku/commit/200d1cbe03c735df3c70ef87d9f211d227329feb)) `+48 / -31 across 10 file(s)` - Aleksei Burmistrov
- **(domain)** construct series and movies with new - ([08c4d21](https://github.com/MrEhbr/yokoku/commit/08c4d2116b6f9630a2a0135b1c8c18790fb08c0d)) `+69 / -69 across 18 file(s)` - Aleksei Burmistrov
- **(downloads)** [**breaking**] publish download events after saving - ([25e2ee2](https://github.com/MrEhbr/yokoku/commit/25e2ee2da45982e15fbf67f16b67e4b9fcbd02f3)) `+53 / -30 across 9 file(s)` - Aleksei Burmistrov
- **(events)** drop recycled from FileDeleted - ([14a1437](https://github.com/MrEhbr/yokoku/commit/14a143777378979822afe30d5269d2dd9a383678)) `+36 / -38 across 13 file(s)` - Aleksei Burmistrov
- **(events)** give each event its own struct - ([ea3db45](https://github.com/MrEhbr/yokoku/commit/ea3db45dab541c27fe17b269d26d39f034b72381)) `+469 / -343 across 37 file(s)` - Aleksei Burmistrov
- **(events)** handle each event type in its own Handler - ([b725210](https://github.com/MrEhbr/yokoku/commit/b725210480420c2ac0de91dc5d70388f45ace0e4)) `+321 / -185 across 20 file(s)` - Aleksei Burmistrov
- **(events)** make the event log concrete - ([83a9f38](https://github.com/MrEhbr/yokoku/commit/83a9f38e6fbf91cf018ef9dfdc940e592d518fe4)) `+462 / -518 across 30 file(s)` - Aleksei Burmistrov
- **(events)** deliver to subscriptions directly - ([df8b869](https://github.com/MrEhbr/yokoku/commit/df8b869d9321642228c972b5e162ae95693d033f)) `+42 / -70 across 8 file(s)` - Aleksei Burmistrov
- **(events)** put the event log's storage behind EventStore - ([501d506](https://github.com/MrEhbr/yokoku/commit/501d5069bf0305202761fb2218319efaeac94c28)) `+250 / -182 across 23 file(s)` - Aleksei Burmistrov
- **(events)** import the event contract from yokoku-domain only - ([f0bfcbc](https://github.com/MrEhbr/yokoku/commit/f0bfcbcee182c836f334783c83ee2f8ecde8322a)) `+174 / -133 across 51 file(s)` - Aleksei Burmistrov
- **(jobs)** run scheduled jobs on a tokio loop instead of apalis - ([c8467c2](https://github.com/MrEhbr/yokoku/commit/c8467c2c18af9500f9987411e2c467d1eee0ef82)) `+83 / -145 across 5 file(s)` - Aleksei Burmistrov
- **(jobs)** spawn the jobs from the App - ([d1fd4dd](https://github.com/MrEhbr/yokoku/commit/d1fd4ddfdcfbdb727b39fdfd32809502a99870b6)) `+10 / -40 across 2 file(s)` - Aleksei Burmistrov
- **(jobs)** parse cron schedules when the configuration loads - ([73d8b99](https://github.com/MrEhbr/yokoku/commit/73d8b996270925f4956285bd88ed1995edd166eb)) `+59 / -60 across 2 file(s)` - Aleksei Burmistrov
- **(jobs)** inline the metadata refresh job - ([2750a6c](https://github.com/MrEhbr/yokoku/commit/2750a6c83b108fbcba50174327da3c194f4f0b38)) `+7 / -11 across 1 file(s)` - Aleksei Burmistrov
- **(jobs)** run scheduled jobs from a Job enum - ([e5161a1](https://github.com/MrEhbr/yokoku/commit/e5161a13affe14370229f6be6bff089dc972b24b)) `+77 / -52 across 2 file(s)` - Aleksei Burmistrov
- **(jobs)** inline until into the tick loop - ([02e805d](https://github.com/MrEhbr/yokoku/commit/02e805df72f0949dc29e60641f6ee05711c76fe9)) `+3 / -6 across 1 file(s)` - Aleksei Burmistrov
- **(library)** compare titles case-insensitively without allocating - ([732c9d8](https://github.com/MrEhbr/yokoku/commit/732c9d8d8cd2cb6ba9856a80ee88991dcfc6dedb)) `+14 / -9 across 2 file(s)` - Aleksei Burmistrov
- **(library)** [**breaking**] publish library events after saving - ([01c58bd](https://github.com/MrEhbr/yokoku/commit/01c58bd7ac4d6093515fbca398138c3dcce2e644)) `+100 / -112 across 20 file(s)` - Aleksei Burmistrov
- **(library)** name new item folders with Naming directly - ([cadd1f0](https://github.com/MrEhbr/yokoku/commit/cadd1f0a71c8f37b3e829f7c89eb6974d4ac3f48)) `+29 / -52 across 5 file(s)` - Aleksei Burmistrov
- **(media)** [**breaking**] publish media events after saving - ([5e73487](https://github.com/MrEhbr/yokoku/commit/5e7348757e9d99db914d0dfcb5ea917766ac1fc8)) `+105 / -79 across 16 file(s)` - Aleksei Burmistrov
- **(media)** store how an import row settles a taken target as a resolution - ([00d7b0d](https://github.com/MrEhbr/yokoku/commit/00d7b0da829209268d3459f64c34795e14f1898c)) `+77 / -42 across 16 file(s)` - Aleksei Burmistrov
- **(service)** stop the jobs, then the rest, through two tokens and JoinSets - ([0692776](https://github.com/MrEhbr/yokoku/commit/069277653f1ab98f4ae71c72abd2ce49d2033945)) `+27 / -32 across 3 file(s)` - Aleksei Burmistrov
- **(settings)** describe the Settings page's fields in the configuration - ([ac1a5b8](https://github.com/MrEhbr/yokoku/commit/ac1a5b81005fe28242e67260c8a8ad607a0e5fef)) `+421 / -334 across 11 file(s)` - Aleksei Burmistrov
- **(test)** name the CLI test binary cli - ([cf5ab5d](https://github.com/MrEhbr/yokoku/commit/cf5ab5d9d05de420821d1d7c4fb2e1a92c7213f3)) `+61 / -61 across 2 file(s)` - Aleksei Burmistrov
- **(web)** delete files only through the remove dialog - ([6b4ab97](https://github.com/MrEhbr/yokoku/commit/6b4ab97ace25d18310f5d574cc99e4fceba279bd)) `+11 / -150 across 6 file(s)` - Aleksei Burmistrov
- **(yokoku)** build optional item args, numbering and log filters without repetition - ([a11f1bd](https://github.com/MrEhbr/yokoku/commit/a11f1bd68df5582d6eb6899949a64d57e09a1a8c)) `+30 / -29 across 7 file(s)` - Aleksei Burmistrov
- use match for file and progress status branching - ([6eeadcc](https://github.com/MrEhbr/yokoku/commit/6eeadcc7e20b8acc2d596b38ec5ef5a186983cc1)) `+18 / -22 across 3 file(s)` - Aleksei Burmistrov
-  [**breaking**]refresh metadata only on request - ([29eedcc](https://github.com/MrEhbr/yokoku/commit/29eedcc1447f36441dac2560125d5f54205bf72f)) `+2 / -32 across 8 file(s)` - Aleksei Burmistrov
- rename types whose names misled - ([d6c85c5](https://github.com/MrEhbr/yokoku/commit/d6c85c59677b6b7e120826db7bcae1436fd15449)) `+1014 / -994 across 65 file(s)` - Aleksei Burmistrov
- move title_with_year into the domain - ([4f1989c](https://github.com/MrEhbr/yokoku/commit/4f1989ccc05ae963aa1b5914298ed519358d0e36)) `+35 / -28 across 9 file(s)` - Aleksei Burmistrov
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

- **(yokoku)** keep one CLI test per wiring path, use the shared mocks, and cover movie roots and files - ([bfd3bbd](https://github.com/MrEhbr/yokoku/commit/bfd3bbd1650a4237d60cb0bd98a640e7709cf784)) `+51 / -102 across 6 file(s)` - Aleksei Burmistrov
- **(yokoku)** check a setting reload with a short event poll - ([ada6ef8](https://github.com/MrEhbr/yokoku/commit/ada6ef8169777861149e51070ff679c851b34f2c)) `+1 / -0 across 1 file(s)` - Aleksei Burmistrov
- benchmark library listing and scanning - ([0ef5bf9](https://github.com/MrEhbr/yokoku/commit/0ef5bf9f63d6eed886d5154439df2b6b51d74e94)) `+168 / -10 across 1 file(s)` - Aleksei Burmistrov
- isolate metadata CLI tests from the shell's TVDB key - ([53d631d](https://github.com/MrEhbr/yokoku/commit/53d631d0112500030665a877d1889306f2ce6055)) `+2 / -1 across 1 file(s)` - Aleksei Burmistrov
- cover Transmission connection testing and scheduled jobs through the web API - ([544b666](https://github.com/MrEhbr/yokoku/commit/544b666173e5131f546d5600e23860ed109eaf1d)) `+77 / -1 across 1 file(s)` - Aleksei Burmistrov

### Statistics

- 154 commit(s) contributed to the release.
- 6 day(s) between first and last commit.
- 154 commit(s) parsed as conventional.
- Diff totals: +72065 / -48568 across 2594 file change(s) (sum across commits, may double-count files touched in multiple commits).


