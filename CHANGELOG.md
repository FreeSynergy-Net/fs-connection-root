# Changelog

## 0.2.0

Working version, only lightly tested, may change.

- Changed (breaking, names only; AI-written, Claude Sonnet 5.5): the crate `fs-connection-contract` 0.1.0 is now `fs-core-connections`, the family root of the connections in the trunk `fs-core-*` (repo `fs-connection-root` is renamed to `fs-core-connections`). The old name stays in the registry as released, with no re-export and no successor line; the tag `v0.1.0` of the old crate stays, which is why this is 0.2.0.

## 0.1.0

- Added (AI-written, Claude Sonnet 5.5): the crate `fs-connection-contract` 0.1.0, the contract of the connections to outside services. The checked values (`ServiceKind`, `WayName`, `AccountId`, `LeaseRef` whose `Debug` hides it, `ServiceEndpoint`), the `Connection` trait whose every method answers `Unsupported` unless a kind overrides it (`check(door)`, `capabilities()`, `call(door, request)`), the `EgressDoor` port minted for ONE caller and ONE account (`account()` and `send(request)` name no other account), the closed refusal codes (`RefusalCode`), the bounded `Request` and `Answer` (4 MiB, their `Debug` prints the length only) and the status of an account (`AccountStatus`). A kind never sees an address or a credential: the door reads them from the stored record.
- Added (AI-written, Claude Sonnet 5.5): one address parser, `ServiceEndpoint::parse`: only `https`, a host of lowercase ASCII labels with a dot (a host of one label, a label that starts with `0x`, an IP literal and an all-numeric last label are refused), no userinfo, no percent-escaped `@` or `:`, no backslash, no whitespace or control character, no non-ASCII byte, an optional port from 1 to 65535, and no fragment (`#`): a fragment is never sent, so `path()` holds the path and the query only.
