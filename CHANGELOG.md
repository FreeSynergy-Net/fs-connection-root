# Changelog

## 0.3.0

Working version, only lightly tested, may change.

- Added (additive, a new module; written with AI help, Claude Opus 5.5): the port of one HTTPS GET for a kind that only reads one allow-listed host, moved here from the GitHub kind so the kind and the one HTTP implementation (`fs-connection-http`) share it. ONE port, `HttpGet::get_into(path, options, if_none_match, sink)`: `GetOptions` hold the ceiling per call (`ByteCeiling`, 1 byte to `ASSET_BODY_MAX` = 64 MiB), the kind of answer from the closed `AcceptKind` (`Json`, the default, or `OctetStream` for the raw bytes of an asset; the implementation maps it to its exact `Accept` header, a caller writes no header text) and the length the caller knows; the body streams into a synchronous sink (`Sink`, which may answer `Stop::Refused`); the bytes already given to the sink are not a result, only `Ok` is. `Streamed` carries the status, the closed `Outcome` (`Body`, `NotModified` for `304`, `Moved { location }` for `301`/`302`/`303`/`307`/`308` with the location checked by the one address parser; a move is never followed), the counted length, the entity tag and `x-ratelimit-remaining`, `x-ratelimit-reset`, `retry-after`. `get_buffered` is the small GET over the same port (JSON, ceiling `GET_BODY_MAX` = 1 MiB) answering a `Response` (head and body; its `Debug` prints the status and the length only). `Unreachable` holds the closed `UnreachableReason` (`network`, `timeout`, `deadline`, `too-slow`, `too-large`, `wrong-length`, `stopped`, `bad-header`, `lease-refused`, `refused-address`, `bad-url`); `check_entity_tag` is the one rule of an entity tag for an `ETag` that came and an `If-None-Match` that goes. New dependency: `async-trait`.

## 0.2.0

Working version, only lightly tested, may change.

- Changed (breaking, names only; AI-written, Claude Sonnet 5.5): the crate `fs-connection-contract` 0.1.0 is now `fs-core-connections`, the family root of the connections in the trunk `fs-core-*` (repo `fs-connection-root` is renamed to `fs-core-connections`). The old name stays in the registry as released, with no re-export and no successor line; the tag `v0.1.0` of the old crate stays, which is why this is 0.2.0.

## 0.1.0

- Added (AI-written, Claude Sonnet 5.5): the crate `fs-connection-contract` 0.1.0, the contract of the connections to outside services. The checked values (`ServiceKind`, `WayName`, `AccountId`, `LeaseRef` whose `Debug` hides it, `ServiceEndpoint`), the `Connection` trait whose every method answers `Unsupported` unless a kind overrides it (`check(door)`, `capabilities()`, `call(door, request)`), the `EgressDoor` port minted for ONE caller and ONE account (`account()` and `send(request)` name no other account), the closed refusal codes (`RefusalCode`), the bounded `Request` and `Answer` (4 MiB, their `Debug` prints the length only) and the status of an account (`AccountStatus`). A kind never sees an address or a credential: the door reads them from the stored record.
- Added (AI-written, Claude Sonnet 5.5): one address parser, `ServiceEndpoint::parse`: only `https`, a host of lowercase ASCII labels with a dot (a host of one label, a label that starts with `0x`, an IP literal and an all-numeric last label are refused), no userinfo, no percent-escaped `@` or `:`, no backslash, no whitespace or control character, no non-ASCII byte, an optional port from 1 to 65535, and no fragment (`#`): a fragment is never sent, so `path()` holds the path and the query only.
