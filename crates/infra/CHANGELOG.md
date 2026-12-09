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

## [0.11.0](https://github.com/MrEhbr/yokoku/compare/v0.8.0..v0.11.0) - 2026-10-24

### Features

- **(notifications)** add ntfy and a test notification in Settings - ([6bf8108](https://github.com/MrEhbr/yokoku/commit/6bf810883056f55b64e4293175fb7b04e9d6872d)) `+354 / -9 across 19 file(s)` - Aleksei Burmistrov
- **(notifications)** notify about imports, reviews, failures and torrents - ([66bc5db](https://github.com/MrEhbr/yokoku/commit/66bc5db5928964154e353be294eaab079202ff02)) `+741 / -27 across 19 file(s)` - Aleksei Burmistrov

### Refactoring

- replace Handler&lt;E> and Subscription with a Subscriber trait - ([bca60b8](https://github.com/MrEhbr/yokoku/commit/bca60b83b3dc81b4f239880e71edd6bd172b9c15)) `+459 / -626 across 35 file(s)` - Aleksei Burmistrov
- add a Job trait and run each job's logic in its own run - ([abb8ec8](https://github.com/MrEhbr/yokoku/commit/abb8ec87b7d08a4d4a7776b58e047df413fd5570)) `+674 / -519 across 29 file(s)` - Aleksei Burmistrov

### Statistics

- 4 commit(s) contributed to the release.
- 1 day(s) between first and last commit.
- 4 commit(s) parsed as conventional.
- Diff totals: +2228 / -1181 across 102 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 17 day(s) since the previous release.

## [0.8.0](https://github.com/MrEhbr/yokoku/compare/v0.7.0..v0.8.0) - 2026-10-07

### Features

- show IMDb ratings on series and movie pages - ([6c8d881](https://github.com/MrEhbr/yokoku/commit/6c8d88126a7b80540739513bed590e47aa3d3c1d)) `+1257 / -86 across 67 file(s)` - Aleksei Burmistrov

### Miscellaneous Chores

- **(infra)** rebuild when a migration changes - ([a170e38](https://github.com/MrEhbr/yokoku/commit/a170e3889665140d6a4af3b3f8d110a008bee6df)) `+3 / -0 across 1 file(s)` - Aleksei Burmistrov

### Statistics

- 2 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 2 commit(s) parsed as conventional.
- Diff totals: +1260 / -86 across 68 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 2 day(s) since the previous release.

## [0.7.0](https://github.com/MrEhbr/yokoku/compare/v0.6.0..v0.7.0) - 2026-10-05

### Features

- search releases through Jackett - ([aac4ffc](https://github.com/MrEhbr/yokoku/commit/aac4ffc48e902beffbf56d9efa2fbc51eba202c3)) `+1731 / -41 across 41 file(s)` - Aleksei Burmistrov
- choose trackers to search - ([e51c7f4](https://github.com/MrEhbr/yokoku/commit/e51c7f4eb961abf847ddd761e51b005ad45c3581)) `+746 / -172 across 24 file(s)` - Aleksei Burmistrov

### Statistics

- 2 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 2 commit(s) parsed as conventional.
- Diff totals: +2477 / -213 across 65 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 1 day(s) since the previous release.

## [0.6.0](https://github.com/MrEhbr/yokoku/compare/v0.3.0..v0.6.0) - 2026-10-04

### Features

- **(import)** merge external audio and subtitles into the video - ([bc17d07](https://github.com/MrEhbr/yokoku/commit/bc17d07b38e1c0cfe3e2be61f17c34e6ae3dcb6e)) `+642 / -74 across 23 file(s)` - Aleksei Burmistrov
- show free disk space - ([9991666](https://github.com/MrEhbr/yokoku/commit/99916663586f6b87ab38efc90e24cacd34f1018e)) `+281 / -21 across 26 file(s)` - Aleksei Burmistrov

### Statistics

- 2 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 2 commit(s) parsed as conventional.
- Diff totals: +923 / -95 across 49 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 1 day(s) since the previous release.

## [0.3.0](https://github.com/MrEhbr/yokoku/compare/v0.2.0..v0.3.0) - 2026-10-03

### Features

- **(library)** read root folders from the config file and name them - ([2160e59](https://github.com/MrEhbr/yokoku/commit/2160e598c49cd96b869a615f97f24a54828738eb)) `+542 / -136 across 35 file(s)` - Aleksei Burmistrov

### Miscellaneous Chores

- cut rationale and fix stale comments - ([d28ece7](https://github.com/MrEhbr/yokoku/commit/d28ece784d5e4156e04d259a06ca549dd6984a92)) `+73 / -101 across 52 file(s)` - Aleksei Burmistrov

### Build

- **(deps)** bump base64 from 0.22.1 to 0.23.1 (#4) - ([311d8e6](https://github.com/MrEhbr/yokoku/commit/311d8e682f2c5550d6e13ab43e7484b4ba0abba6)) `+2 / -2 across 2 file(s)` - dependabot[bot]

### Statistics

- 3 commit(s) contributed to the release.
- 1 day(s) between first and last commit.
- 3 commit(s) parsed as conventional.
- Diff totals: +617 / -239 across 89 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 1 day(s) since the previous release.

## [0.2.0](https://github.com/MrEhbr/yokoku/compare/v0.1.0..v0.2.0) - 2026-10-02

### Features

- **(config)** [**breaking**] read environment variables with the YOKOKU__ prefix - ([21711dd](https://github.com/MrEhbr/yokoku/commit/21711ddad3d9b764d9416d9bd6d06ea11f7742ce)) `+70 / -69 across 17 file(s)` - Aleksei Burmistrov

### Refactoring

- **(infra)** use ring instead of aws-lc for TLS - ([3b6245a](https://github.com/MrEhbr/yokoku/commit/3b6245a472be0a36a7607b4327074cc233d3d013)) `+13 / -55 across 9 file(s)` - Aleksei Burmistrov

### Statistics

- 2 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 2 commit(s) parsed as conventional.
- Diff totals: +83 / -124 across 26 file change(s) (sum across commits, may double-count files touched in multiple commits).

## [0.1.0] - 2026-10-02

### Bug Fixes

- **(db)** check the revision in the save's own upsert - ([a0b5aa7](https://github.com/MrEhbr/yokoku/commit/a0b5aa72c327be08502196c2edac0e73de22a79e)) `+89 / -40 across 6 file(s)` - Aleksei Burmistrov
- **(fs)** let a panic in blocking file work reach its caller - ([6cb6d31](https://github.com/MrEhbr/yokoku/commit/6cb6d319effb715efff9cf0b6dd638249bdbb65c)) `+20 / -1 across 1 file(s)` - Aleksei Burmistrov

### Features

- **(integrations)** sync watched files from the Jellyfin user's played items - ([92e7573](https://github.com/MrEhbr/yokoku/commit/92e75734adcc561019e8cada7c63ebf6e57e9e72)) `+760 / -16 across 20 file(s)` - Aleksei Burmistrov
- **(nix)** run Jellyfin and Transmission for development and integration tests - ([ac038bb](https://github.com/MrEhbr/yokoku/commit/ac038bb11943b69589467d2ff00bdb28be925e1c)) `+479 / -39 across 10 file(s)` - Aleksei Burmistrov
- **(review)** match imports in a table that keeps partial matches - ([cc29a06](https://github.com/MrEhbr/yokoku/commit/cc29a068f167dbfe4ec9c8b7114c0ce36881291c)) `+1397 / -663 across 25 file(s)` - Aleksei Burmistrov

### Performance

- **(media)** read an item's files, details and folders once - ([31d8cc6](https://github.com/MrEhbr/yokoku/commit/31d8cc68431cc0a655ecb42a9e5995734c66017b)) `+161 / -39 across 7 file(s)` - Aleksei Burmistrov

### Refactoring

- **(db)** open transactions from the pool directly - ([88d0afd](https://github.com/MrEhbr/yokoku/commit/88d0afda241db649f44b3ef0827d3f821d8f6deb)) `+6 / -10 across 6 file(s)` - Aleksei Burmistrov
- **(db)** bind file target columns at each statement - ([6d59ae0](https://github.com/MrEhbr/yokoku/commit/6d59ae033ad5f00d60506ccad4dc909c46309be8)) `+31 / -19 across 1 file(s)` - Aleksei Burmistrov
- **(db)** name storage modules after their tables - ([76daa22](https://github.com/MrEhbr/yokoku/commit/76daa2267057284155a59e26adac4a5adc7c1d2c)) `+1410 / -1413 across 17 file(s)` - Aleksei Burmistrov
- **(domain)** construct series and movies with new - ([08c4d21](https://github.com/MrEhbr/yokoku/commit/08c4d2116b6f9630a2a0135b1c8c18790fb08c0d)) `+69 / -69 across 18 file(s)` - Aleksei Burmistrov
- **(events)** import the event contract from yokoku-domain only - ([f0bfcbc](https://github.com/MrEhbr/yokoku/commit/f0bfcbcee182c836f334783c83ee2f8ecde8322a)) `+174 / -133 across 51 file(s)` - Aleksei Burmistrov
- **(fs)** build every FsError with FsError::new - ([46d83e8](https://github.com/MrEhbr/yokoku/commit/46d83e89a6c3fcf39be1dae1335f020b48212f73)) `+39 / -32 across 3 file(s)` - Aleksei Burmistrov
- **(jellyfin)** inline the unavailable error helper - ([0a9fe61](https://github.com/MrEhbr/yokoku/commit/0a9fe61a301669b13a9b4f92c3051a61a2e391ca)) `+3 / -7 across 1 file(s)` - Aleksei Burmistrov
- **(jellyfin)** read JSON answers through one get helper - ([e6eed27](https://github.com/MrEhbr/yokoku/commit/e6eed274df18486d849596542b546ac803011388)) `+7 / -3 across 1 file(s)` - Aleksei Burmistrov
- **(media)** share the conversion of stored media info - ([e2d41e9](https://github.com/MrEhbr/yokoku/commit/e2d41e9f43f3758f89b3871d67a1ab10c7e883e1)) `+23 / -21 across 1 file(s)` - Aleksei Burmistrov
- **(metadata)** inline the unavailable and invalid error helpers - ([e012a00](https://github.com/MrEhbr/yokoku/commit/e012a00be305d9eec2a4aad3d323232d9525f33d)) `+9 / -16 across 3 file(s)` - Aleksei Burmistrov
- **(metadata)** parse source dates while deserializing - ([7cff418](https://github.com/MrEhbr/yokoku/commit/7cff418fca0cc70a8120abaddcbe17e75c159f77)) `+48 / -35 across 7 file(s)` - Aleksei Burmistrov
- **(transmission)** inline the unavailable error helper - ([bac1bfd](https://github.com/MrEhbr/yokoku/commit/bac1bfd547bd16f4f4a33e72900a13c9930e320c)) `+3 / -6 across 1 file(s)` - Aleksei Burmistrov
- merge the adapter crates into yokoku-infra - ([c14927a](https://github.com/MrEhbr/yokoku/commit/c14927a5ef1b652597d5db64914ce296dd6b36b1)) `+12086 / -12247 across 190 file(s)` - Aleksei Burmistrov
- merge the feature crates into yokoku-core - ([e91cb85](https://github.com/MrEhbr/yokoku/commit/e91cb85b0e074602ca182b8f769e690522b656bb)) `+11538 / -11700 across 262 file(s)` - Aleksei Burmistrov

### Tests

- keep proptest regressions where multi-file test binaries look - ([8981395](https://github.com/MrEhbr/yokoku/commit/8981395eb5a52a3c61182794964e8a7932c14f02)) `+22 / -22 across 6 file(s)` - Aleksei Burmistrov

### Statistics

- 21 commit(s) contributed to the release.
- 1 day(s) between first and last commit.
- 21 commit(s) parsed as conventional.
- Diff totals: +28374 / -26531 across 637 file change(s) (sum across commits, may double-count files touched in multiple commits).


