# fs-core-connections

The platform-free contract of the connections to outside services (`fs-connection-*`): the checked values (`ServiceKind`, `WayName`, `AccountId`, `LeaseRef`, `ServiceEndpoint`), the `Connection` trait whose every method answers `Unsupported` unless a kind overrides it, and the `EgressDoor` a kind sends through. A kind gets a door minted for one caller and one account; the door reads the stored endpoint and credential reference at call time. No method takes or returns a secret.

The port `HttpGet` is the way out for a kind that only reads one allow-listed host: one HTTPS GET whose body streams into a sink under a ceiling per call (at most 64 MiB), asking for JSON or the raw bytes of an asset (a closed `AcceptKind`), answered by `Streamed` (a body, not modified, or a move that is never followed) or an `Unreachable` with a closed reason; `get_buffered` holds a body of at most 1 MiB whole. The one implementation is `fs-connection-http`.

Status: 0.2.0, working version, only lightly tested.
